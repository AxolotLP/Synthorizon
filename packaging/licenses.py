"""Collects the license texts of all linked Rust crates. Usage: licenses.py TARGET FOLDER"""
import json
import pathlib
import shutil
import subprocess
import sys

target, out = sys.argv[1], pathlib.Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)


def cargo(*args):
    done = subprocess.run(["cargo", *args, "--locked"], check=True, capture_output=True, encoding="utf-8")
    return done.stdout


tree = cargo("tree", "-e", "normal", "--target", target, "--prefix", "none", "-f", "{p}")
used = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
index = []
for p in json.loads(cargo("metadata", "--format-version", "1", "--filter-platform", target))["packages"]:
    if (p["name"], "v" + p["version"]) not in used or p["name"] == "synthorizon":
        continue
    index.append(f'{p["name"]} {p["version"]}: {p["license"] or "see file"} – {p["repository"] or ""}')
    for f in pathlib.Path(p["manifest_path"]).parent.iterdir():
        if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE")):
            d = out / f'{p["name"]}-{p["version"]}'
            d.mkdir(exist_ok=True)
            shutil.copyfile(f, d / f.name)
(out / "INDEX.txt").write_text("\n".join(sorted(index)) + "\n", encoding="utf-8")
