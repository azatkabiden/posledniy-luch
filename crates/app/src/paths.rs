//! Where the cache, the settings and the photos live. A game built from source keeps everything in the
//! project folder. A downloaded one keeps the cache and the settings where the system stores app data, and
//! the photos in "Pictures".
use crate::system;
use core3d::{
    both,
    lang::{GAME, Lang, Text, t},
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering::Relaxed},
};
use ui::Settings;

#[derive(Clone)]
pub struct Paths {
    pub root: PathBuf,
    /// The system "Pictures" folder; empty if the photos lie next to everything else.
    pictures: Option<PathBuf>,
}

/// The name of the data folder. It does not depend on the language: otherwise changing it would lose the
/// progress.
const DATA: &str = GAME.of(Lang::Ru);
/// Photos, when they lie next to the game.
const SHOTS: Text = t("Снимки", "Photos");

fn writable(dir: &Path) -> bool {
    let probe = dir.join(".probe");
    let ok = std::fs::create_dir_all(dir).is_ok() && std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(probe);
    ok
}
/// The project folder is the nearest ancestor of the program that holds both Cargo.toml and crates/.
fn project(exe: &Path) -> Option<PathBuf> {
    exe.ancestors().find(|d| d.join("Cargo.toml").is_file() && d.join("crates").is_dir()).map(Path::to_path_buf)
}

impl Paths {
    /// Everything in one folder.
    pub fn at(root: PathBuf) -> Self {
        Self { pictures: None, root }
    }
    pub fn find() -> Self {
        // A launch from scratch and checks away from your own settings: LUCH_ROOT=/any/where ./play
        if let Some(root) = std::env::var_os("LUCH_ROOT").map(PathBuf::from).filter(|r| writable(&r.join("cache"))) {
            return Self::at(root);
        }
        let exe = std::env::current_exe().and_then(|p| p.canonicalize()).unwrap_or_default();
        if let Some(root) = project(&exe).filter(|r| writable(&r.join("cache"))) {
            return Self::at(root);
        }
        let root = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join(DATA);
        let _ = std::fs::create_dir_all(root.join("cache"));
        Self { pictures: dirs::picture_dir(), root }
    }
    fn photos(&self) -> PathBuf {
        self.pictures.as_ref().map_or_else(|| self.root.join(SHOTS.get()), |p| p.join(GAME.get()))
    }
    /// What to tell the player about a finished photo.
    pub fn saved_to(&self) -> Text {
        if self.pictures.is_none() {
            t("Снимок сохранён в папку «Снимки»", "Photo saved to the Photos folder")
        } else {
            t("Снимок сохранён в «Изображения»", "Photo saved to Pictures")
        }
    }
    pub fn cache(&self) -> PathBuf {
        self.root.join("cache")
    }
    fn settings_file(&self) -> PathBuf {
        self.cache().join("settings.txt")
    }
    /// The settings have been saved before: this is not the first launch.
    pub fn settled(&self) -> bool {
        self.settings_file().exists()
    }
    /// On the first launch the language is taken from the system. In a file that has none yet the game was
    /// Russian, and it stays so.
    pub fn load_settings(&self) -> Settings {
        // A damaged byte must not cost all the settings at once.
        std::fs::read(self.settings_file()).map_or_else(|_| Settings { lang: Lang::choose(system::languages()), ..Settings::default() }, |b| Settings::parse(&String::from_utf8_lossy(&b)))
    }
    /// Through a temporary file: a shutdown in the middle of writing will not leave empty settings.
    pub fn save_settings(&self, s: &Settings) {
        let (to, tmp) = (self.settings_file(), self.cache().join("settings.tmp"));
        // Keys this build does not know stay: a newer version may have written the settings.
        let rest = std::fs::read(&to).map(|b| Settings::rest(&String::from_utf8_lossy(&b))).unwrap_or_default();
        if let Err(e) = std::fs::write(&tmp, s.to_text() + &rest).and_then(|()| std::fs::rename(&tmp, &to)) {
            both!(eprintln!, "настройки не сохранились: {e}", "settings were not saved: {e}");
        }
    }
    /// Finished levels and the chosen rider.
    pub fn progress(&self) -> PathBuf {
        self.cache().join("progress.txt")
    }
    /// A free name for a new photo. The file appears later, so numbers already handed out are not repeated.
    pub fn next_photo(&self) -> PathBuf {
        static GIVEN: AtomicU32 = AtomicU32::new(0);
        let dir = self.photos();
        let name = |i| dir.join(format!("{GAME} {i:03}.png"));
        let i = (GIVEN.load(Relaxed) + 1..).find(|i| !name(*i).exists()).unwrap();
        GIVEN.store(i, Relaxed);
        name(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn broken_byte_keeps_settings_and_photos_do_not_collide() {
        let p = Paths::at(std::env::temp_dir().join("luch-test-paths"));
        let _ = std::fs::remove_dir_all(&p.root);
        std::fs::create_dir_all(p.cache()).unwrap();
        std::fs::write(p.cache().join("settings.txt"), b"volume = 3\n\xff\xfe\nmusic = 1\n").unwrap();
        let s = p.load_settings();
        assert_eq!((s.master, s.music), (3, 1));
        std::fs::write(p.cache().join("settings.txt"), "volume = 3\nmoon = full   # from a newer version\n").unwrap();
        (0..2).for_each(|_| p.save_settings(&s));
        let text = std::fs::read_to_string(p.cache().join("settings.txt")).unwrap();
        assert_eq!((text.matches("moon = full").count(), text.matches("volume").count()), (1, 1));
        assert_ne!(p.next_photo(), p.next_photo(), "the first photo is still being written");
        let _ = std::fs::remove_dir_all(&p.root);
    }
    #[test]
    fn project_is_found_from_target_and_bundle() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
        for exe in ["target/release/luch", "Последний луч.app/Contents/MacOS/luch"] {
            assert_eq!(project(&root.join(exe)).as_deref(), Some(root));
        }
        assert_eq!(project(Path::new("/Applications/Последний луч.app/Contents/MacOS/luch")), None);
    }
}
