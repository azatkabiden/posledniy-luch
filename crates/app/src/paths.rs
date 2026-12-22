//! Где лежат кеш, настройки и снимки: в папке проекта, а если её нет или туда нельзя писать, в ~/Library/Caches.
use std::path::{Path, PathBuf};
use ui::Settings;

#[derive(Clone)]
pub struct Paths {
    pub root: PathBuf,
}

fn writable(dir: &Path) -> bool {
    let probe = dir.join(".probe");
    let ok = std::fs::create_dir_all(dir).is_ok() && std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(probe);
    ok
}
/// Папка проекта это ближайший предок программы, где лежат и Cargo.toml, и crates/.
fn project(exe: &Path) -> Option<PathBuf> {
    exe.ancestors().find(|d| d.join("Cargo.toml").is_file() && d.join("crates").is_dir()).map(Path::to_path_buf)
}

impl Paths {
    pub fn find() -> Self {
        let exe = std::env::current_exe().and_then(|p| p.canonicalize()).unwrap_or_default();
        let root = project(&exe).filter(|r| writable(&r.join("cache"))).unwrap_or_else(|| {
            let home = std::env::var_os("HOME").map_or_else(std::env::temp_dir, PathBuf::from);
            home.join("Library/Caches/Последний луч")
        });
        let _ = std::fs::create_dir_all(root.join("cache"));
        Self { root }
    }
    pub fn cache(&self) -> PathBuf {
        self.root.join("cache")
    }
    fn settings_file(&self) -> PathBuf {
        self.cache().join("settings.txt")
    }
    pub fn load_settings(&self) -> Settings {
        std::fs::read_to_string(self.settings_file()).map_or_else(|_| Settings::default(), |t| Settings::parse(&t))
    }
    /// Через временный файл: выключение посреди записи не оставит пустых настроек.
    pub fn save_settings(&self, s: &Settings) {
        let (to, tmp) = (self.settings_file(), self.cache().join("settings.tmp"));
        if let Err(e) = std::fs::write(&tmp, s.to_text()).and_then(|()| std::fs::rename(&tmp, &to)) {
            eprintln!("настройки не сохранились: {e}");
        }
    }
    /// Свободное имя для нового снимка.
    pub fn next_photo(&self) -> PathBuf {
        let dir = self.root.join("Снимки");
        (1..).map(|i| dir.join(format!("Последний луч {i:03}.png"))).find(|p| !p.exists()).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_is_found_from_target_and_bundle() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
        for exe in ["target/release/luch", "Последний луч.app/Contents/MacOS/luch"] {
            assert_eq!(project(&root.join(exe)).as_deref(), Some(root));
        }
        assert_eq!(project(Path::new("/Applications/Последний луч.app/Contents/MacOS/luch")), None);
    }
}
