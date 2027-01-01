#!/usr/bin/env python3
"""Keeps only the code for one system. The branches build/linux, build/windows and build/macos are made with it.

Usage, in a clean copy of the main branch: packaging/only.py linux|windows|macos
"""
import pathlib
import re
import shutil
import sys

OS = sys.argv[1]
TRUE = {"linux": {"unix", 'target_os = "linux"'}, "windows": {"windows"}, "macos": {"unix", 'target_os = "macos"'}}[OS]
KNOWN = {"unix", "windows", 'target_os = "linux"', 'target_os = "macos"'}


def holds(cond):
    """True, False, or None if it is not about the system"""
    cond = cond.strip()
    if m := re.fullmatch(r"not\((.*)\)", cond):
        inner = holds(m[1])
        return None if inner is None else not inner
    return cond in TRUE if cond in KNOWN else None


def skip(s, i):
    """End of the string, character or comment at i, otherwise i"""
    if s.startswith("//", i):
        return s.index("\n", i)
    if s[i] == '"':
        return re.compile(r'"(\\.|[^"\\])*"', re.S).match(s, i).end()
    if m := re.compile(r"'(\\[^u]|\\u\{\w+\}|[^\\'])'").match(s, i):
        return m.end()
    return i


def closing(s, i):
    """Position after the bracket that belongs to the one at i"""
    depth = 0
    while True:
        j = skip(s, i)
        if j > i:
            i = j
            continue
        depth += (s[i] in "([{") - (s[i] in ")]}")
        i += 1
        if depth == 0:
            return i


def item_end(s, i):
    """End of the item, statement, field or match arm at i"""
    # Commas in the signature of a function do not end it
    body = re.compile(r"(\s*(#\[|//)[^\n]*\n)*\s*(pub )?(unsafe |extern \"C\" )*(fn|impl|mod|struct|enum)\b").match(s, i)
    while True:
        j = skip(s, i)
        if j > i:
            i = j
        elif s.startswith("#[", i):
            i = closing(s, i + 1)
        elif s[i] == "{":
            i = closing(s, i)
            return i + 1 if s[i : i + 1] in (";", ",") else i
        elif s[i] in "([":
            i = closing(s, i)
        elif s[i] == ";" or (s[i] == "," and not body):
            return i + 1
        else:
            i += 1


def cut(s, start, end):
    """Removes whole lines, with the documentation directly above"""
    start = s.rfind("\n", 0, start) + 1
    while m := re.search(r"[ \t]*(///|#\[)[^\n]*\n\Z", s[:start]):
        start = m.start()
    end = s.index("\n", end) + 1
    if s[end : end + 1] == "\n" and s[:start].endswith(("\n\n", "{\n")):
        end += 1
    return s[:start] + s[end:]


def drop(s, text):
    """Removes the item that begins with this text"""
    i = s.index(text)
    return cut(s, i, item_end(s, i))


def resolve(s):
    s = re.sub(r"[ \t]*#\[cfg_attr\((?:not\()?(?:target_os|windows|unix)[^\n]*\n", "", s)
    at = 0
    while m := re.compile(r"[ \t]*#\[cfg\((.*)\)\]\n").search(s, at):
        value = holds(m[1])
        if value is None:
            at = m.end()
        elif not value:
            s = cut(s, m.end() - 2, item_end(s, m.end()))
            at = 0
        else:
            s = s[: m.start()] + s[m.end() :]
            # A block only existed for the condition
            if b := re.compile(r"(\s*(?://[^\n]*\n\s*)*)\{").match(s, m.start()):
                end = closing(s, b.end() - 1)
                s = s[: b.end() - 1] + s[b.end() : end - 1].strip() + s[end:]
    while m := re.search(r"if cfg!\((.*?)\) \{", s):
        end = closing(s, m.end() - 1)
        inner, rest = s[m.end() : end - 1].strip(), s[end:]
        tail = re.match(r" else ", rest)
        if holds(m[1]):
            while tail:
                i = end + tail.end()
                end = closing(s, s.index("{", i))
                tail = re.match(r" else ", s[end:])
            s = s[: m.start()] + inner + s[end:]
        elif s.startswith("if", end + tail.end()):
            s = s[: m.start()] + s[end + tail.end() :]
        else:
            i = end + tail.end()
            end = closing(s, i)
            s = s[: m.start()] + s[i + 1 : end - 1].strip() + s[end:]
    return re.sub(r"(!?)cfg!\((.*?)\)(?=[,;])", lambda m: str(holds(m[2]) != bool(m[1])).lower(), s)


def edit(path, change):
    p = pathlib.Path(path)
    if p.exists():
        old = p.read_text(encoding="utf-8")
        p.write_text(change(old), encoding="utf-8")


def remove(*paths):
    for p in map(pathlib.Path, paths):
        if p.is_dir():
            shutil.rmtree(p)
        else:
            p.unlink(missing_ok=True)


def move(old, new):
    old, new = pathlib.Path(old), pathlib.Path(new)
    if old.exists():
        new.parent.mkdir(exist_ok=True)
        old.replace(new)


# Files
linux = OS == "linux"
if linux:
    remove("src/audio_other.rs", "src/device_other.rs", "src/feed.rs", "src/feed_windows.rs", "src/feed_macos.rs")
    remove("src/input_other.rs")
    move("src/input_linux.rs", "src/audio/input.rs")
else:
    remove("src/desktop.rs", "src/dnd.rs", "src/input_linux.rs", "build.sh")
    move("src/audio_other.rs", "src/audio.rs")
    move("src/device_other.rs", "src/device.rs")
    move("src/input_other.rs", "src/audio/input.rs")
    move(f"src/feed_{OS}.rs", "src/feed/target.rs")
    remove("src/feed_windows.rs", "src/feed_macos.rs")
if OS != "windows":
    remove("build-windows.ps1", "packaging/windows.iss", "build.rs", ".github/workflows/windows.yml")
    remove(*pathlib.Path("assets").glob("*.ico"))
if OS != "macos":
    remove("build-macos.sh", "packaging/Info.plist", "packaging/ffmpeg-macos.sh", ".github/workflows/macos.yml")
if linux:
    remove(".github")
remove("packaging/only.py", "packaging/__pycache__")

for p in [*pathlib.Path("src").rglob("*.rs"), *pathlib.Path("tests").glob("*.rs")]:
    edit(p, lambda s: resolve(s).replace('cfg(all(test, target_os = "linux"))', "cfg(test)"))


def system(s):
    if OS != "windows":
        s = drop(s, "pub fn use_console()")
        if "fn quiet(" in s:
            s = drop(s, "fn quiet(").replace("quiet(exe", "Command::new(exe")
    return s.replace("    #[allow(unused_mut)]\n", "")


edit("src/system.rs", system)
if OS != "windows":
    edit("src/main.rs", lambda s: re.sub(r"[ \t]*(\w+::)?system::use_console\(\);\n", "", s))
    edit("src/main.rs", lambda s: re.sub(r'// No console window[^\n]*\n#!\[windows_subsystem[^\n]*\n', "", s))


def gui(s):
    if linux:
        # Cameras are found at once here
        if "first: bool" in s:
            s = drop(s, "first: bool,")
            s = s.replace("            first: false,\n", "")
            s = s.replace("        if app.first {\n            app.look();\n        }\n", "")
            i = s.index("                if std::mem::take(&mut self.first)")
            s = s[:i] + s[closing(s, s.index("{", s.index("first()", i))) + 1 :]
            s = s.replace("        // Elsewhere this takes too long to wait for it\n", "")
        return s
    s = s.replace("use crate::desktop::Menu;\n", "")
    s = re.sub(r"let cameras = Vec::new\(\);", "let cameras: Vec<Device> = Vec::new();", s)
    s = drop(s, "pub menu: Option<Menu>," if "pub menu:" in s else "menu: Option<Menu>,")
    s = s.replace("            menu: Menu::find().filter(Menu::is_missing),\n", "")
    if "setting_up" in s:
        # Only a web page is opened here, there is nothing to wait for
        s = drop(s, "SetUp(Result<bool, String>),")
        s = drop(s, "Msg::SetUp(r) => {")
        s = drop(s, "setting_up: bool,").replace("            setting_up: false,\n", "")
        s = s.replace("            self.setting_up = true;\n", "            device::set_up();\n")
        s = s.replace("            self.background(|| Msg::SetUp(device::set_up()));\n", "            self.dialog = None;\n")
        s = s.replace("(modal.should_close() && !self.setting_up)", "modal.should_close()")
        i = s.index("ui.add_enabled_ui(!self.setting_up, |ui| {")
        end = item_end(s, i)
        block = s[s.index("{", i) + 1 : s.rindex("}", i, end)]
        s = s[:i] + block.strip() + s[end:]
    if "let add = self.menu" in s:
        s = s.replace("        // Below the other button, so that one does not move under the mouse\n", "")
        s = drop(s, "let add = self.menu")
        i = s.index("        if add && let")
        return s[:i] + s[closing(s, s.index("{", i)) + 1 :]
    s = drop(s, "added: Option<").replace("            added: None,\n", "")
    for start in ("                        if self.menu.is_some()", "                        if let Some((text, since)) = self.added"):
        i = s.index(start)
        s = s[:i] + s[closing(s, s.index("{", i)) + 1 :]
    return s


edit("src/gui.rs", gui)
if not linux:
    edit("src/lib.rs", lambda s: s.replace("pub mod desktop;\n", ""))


def device(s):
    other = "avfoundation" if OS == "windows" else "directshow"
    s = s.replace("set_up() -> Result<bool, String> {", "set_up() {").replace("    Ok(false)\n", "")
    return drop(drop(s, f"fn {other}("), f"fn {other}_list()")


if not linux:
    edit("src/device.rs", device)
if OS == "macos":
    edit("src/feed.rs", lambda s: drop(s, "fn other_programs_see_the_picture()"))
name = {"linux": "Linux", "windows": "Windows", "macos": "macOS"}[OS]
for p in pathlib.Path("src").rglob("*.rs"):
    edit(p, lambda s: re.sub(r"Everything that works differently on [^\n]*", f"Everything special about {name}.", s))
    if not linux:
        edit(p, lambda s: s.replace("Windows and macOS", name))
edit("README.md", lambda s: re.sub(r"(# [^\n]*\n)", rf"\1\n> This branch contains only the code for {name}. It is made from the branch `main` with `packaging/only.py`.\n", s, count=1))

# Texts
unused = ["obs_text", "obs_open"] if linux else ["menu_add", "menu_added", "setup_text", "setup_ok", "setup_failed"]
for p in [pathlib.Path("src/lang.rs"), *pathlib.Path("lang").glob("*.txt")]:
    if p.suffix == ".txt":
        edit(p, lambda s: "".join(l for l in s.splitlines(True) if l.split(" = ")[0] not in unused))
    else:
        edit(p, lambda s: re.sub(rf"\b({'|'.join(unused)})\b ?", "", s))


def cargo(s):
    extra = []
    for m in re.finditer(r"\[target\.'cfg\((.*?)\)'\.(.*?)\]\n(.*?)(?=\n\[)", s, re.S):
        if holds(m[1]):
            extra.append((m[2], m[3].strip("\n") + "\n"))
    s = re.sub(r"\[target\.'cfg\(.*?\)'\..*?\]\n.*?(?=\[(?!\n)[a-z])", "", s, flags=re.S)
    for kind, text in extra:
        if f"[{kind}]" in s:
            s = s.replace(f"[{kind}]\n", f"[{kind}]\n{text}", 1)
        else:
            s = s.replace("[dev-dependencies]", f"[{kind}]\n{text}\n[dev-dependencies]", 1)
    return s if linux else s.replace('"wayland", "x11", ', "")


edit("Cargo.toml", cargo)
