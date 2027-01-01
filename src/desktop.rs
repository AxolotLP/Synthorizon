//! Adds the app to the application menu. Without an entry there, many desktops show no icon in the task bar.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const ID: &str = env!("CARGO_PKG_NAME");

pub struct Menu {
    /// Unpacked `AppImage` with the entry and the icon
    app: PathBuf,
    /// The `AppImage` file itself
    file: PathBuf,
    data: PathBuf,
}

impl Menu {
    /// None = not started as an `AppImage`
    pub fn find() -> Option<Self> {
        let var = |name| std::env::var_os(name).map(PathBuf::from);
        let app = var("APPDIR")?;
        // The variables may also come from another AppImage that has started us
        if !std::env::current_exe().ok()?.starts_with(&app) {
            return None;
        }
        let data = var("XDG_DATA_HOME")
            .filter(|p| p.is_absolute())
            .or_else(|| Some(std::env::home_dir()?.join(".local/share")))?;
        Some(Self {
            app,
            file: var("APPIMAGE")?,
            data,
        })
    }

    fn entry(&self) -> PathBuf {
        self.data.join(format!("applications/{ID}.desktop"))
    }

    /// Whether the entry is missing or belongs to a file that is somewhere else
    pub fn is_missing(&self) -> bool {
        let start = format!("Exec={}", self.file.display());
        let quoted = format!("Exec={}", quote(&self.file));
        fs::read_to_string(self.entry()).map_or(true, |text| {
            !text.lines().any(|l| {
                [&start, &quoted].iter().any(|s| {
                    l.strip_prefix(s.as_str())
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with(" %"))
                })
            })
        })
    }

    pub fn add(&self) -> io::Result<()> {
        let mut entry = String::new();
        for line in fs::read_to_string(self.app.join(format!("{ID}.desktop")))?.lines() {
            match line.strip_prefix("Exec=AppRun") {
                Some(rest) => {
                    entry.push_str(&format!("Exec={}{rest}", quote(&self.file)));
                    // The entry disappears together with the file
                    entry.push_str(&format!("\nTryExec={}", self.file.display()));
                }
                None => entry.push_str(line),
            }
            entry.push('\n');
        }
        let theme = self.data.join("icons/hicolor");
        let icons = theme.join("512x512/apps");
        fs::create_dir_all(&icons)?;
        fs::write(
            icons.join(format!("{ID}.png")),
            fs::read(self.app.join(format!("{ID}.png")))?,
        )?;
        // Tells desktops to look for new icons
        _ = fs::File::open(theme).and_then(|d| d.set_modified(SystemTime::now()));
        fs::create_dir_all(self.data.join("applications"))?;
        fs::write(self.entry(), entry)
    }
}

/// Path as the desktop entry specification wants it
fn quote(path: &Path) -> String {
    let mut out = String::from("\"");
    for c in path.to_string_lossy().chars() {
        match c {
            // The backslash itself has to be escaped once more
            '"' | '`' | '$' => out.push_str("\\\\"),
            '\\' => out.push_str("\\\\\\"),
            '%' => out.push('%'),
            _ => {}
        }
        out.push(c);
    }
    out.push('"');
    out
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn entry_is_added_and_follows_the_file() {
        let dir = std::env::temp_dir().join(format!("{ID}-menu-{}", std::process::id()));
        let app = dir.join("app");
        fs::create_dir_all(&app).unwrap();
        let entry = format!("[Desktop Entry]\nName=X\nExec=AppRun %f\nIcon={ID}\n");
        fs::write(app.join(format!("{ID}.desktop")), entry).unwrap();
        fs::write(app.join(format!("{ID}.png")), "icon").unwrap();
        let mut menu = Menu {
            app,
            file: "/my apps/100%.AppImage".into(),
            data: dir.join("data"),
        };
        assert!(menu.is_missing());
        menu.add().unwrap();
        assert!(!menu.is_missing());
        let text = fs::read_to_string(menu.entry()).unwrap();
        assert!(
            text.contains("\nExec=\"/my apps/100%%.AppImage\" %f\n"),
            "{text}"
        );
        assert!(
            text.contains("\nTryExec=/my apps/100%.AppImage\n"),
            "{text}"
        );
        let icon = format!("data/icons/hicolor/512x512/apps/{ID}.png");
        assert_eq!(fs::read_to_string(dir.join(icon)).unwrap(), "icon");
        menu.file = "/elsewhere/100%.AppImage".into();
        assert!(menu.is_missing());
        menu.add().unwrap();
        assert!(!menu.is_missing());
        fs::remove_dir_all(dir).unwrap();
    }
}
