//! The config file. A crash or a full disk while saving can't destroy it, and a broken file is kept.

use crate::config::Config;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub struct Store {
    folder: PathBuf,
    /// The file could be neither read nor moved aside, so saving would destroy it.
    blocked: bool,
}

pub struct Loaded {
    pub config: Config,
    /// Where a file that could not be read is kept.
    pub broken: Option<PathBuf>,
}

impl Store {
    pub fn new(folder: &Path) -> Store {
        Store { folder: folder.to_owned(), blocked: false }
    }

    fn file(&self) -> PathBuf {
        self.folder.join("profiles.toml")
    }

    pub fn load(&mut self) -> Loaded {
        let text = match fs::read_to_string(self.file()) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Loaded { config: Config::default(), broken: None };
            }
            Err(error) => Err(error.to_string()),
            Ok(text) => toml::from_str(&text).map_err(|error| error.to_string()),
        };
        match text {
            Ok(config) => Loaded { config, broken: None },
            Err(_) => Loaded { config: Config::default(), broken: Some(self.move_aside()) },
        }
    }

    fn move_aside(&mut self) -> PathBuf {
        let name = |number: u32| self.folder.join(format!("profiles.broken-{number}.toml"));
        let kept = (1..).map(name).find(|path| !path.exists()).expect("numbers don't run out");
        self.blocked = fs::rename(self.file(), &kept).is_err();
        if self.blocked { self.file() } else { kept }
    }

    /// Writes a second file and then swaps the two.
    pub fn save(&self, config: &Config) -> io::Result<()> {
        if self.blocked {
            return Err(io::Error::other("the unreadable file is still in the way"));
        }
        fs::create_dir_all(&self.folder)?;
        let new = self.folder.join("profiles.toml.new");
        let mut file = File::create(&new)?;
        file.write_all(toml::to_string_pretty(config).map_err(io::Error::other)?.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(new, self.file())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty folder that is deleted when the test ends.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let path = std::env::temp_dir().join(format!("toneflip-store-{name}-{}", std::process::id()));
            Folder(path)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_config_is_there_again_after_a_restart() {
        let folder = Folder::new("again");
        let mut store = Store::new(&folder.0);
        assert_eq!(store.load().config, Config::default());
        for automatic in [false, true, false] {
            store.save(&Config { automatic, ..Config::default() }).unwrap();
        }
        let loaded = store.load();
        assert_eq!((loaded.config.automatic, loaded.broken), (false, None));
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1, "the second file is gone after the swap");
    }

    #[test]
    fn a_crash_while_saving_leaves_the_old_file() {
        let folder = Folder::new("crash");
        let mut store = Store::new(&folder.0);
        store.save(&Config { automatic: false, ..Config::default() }).unwrap();
        fs::write(folder.0.join("profiles.toml.new"), "half a fi").unwrap();
        assert!(!store.load().config.automatic);
        store.save(&Config::default()).unwrap();
        assert!(store.load().config.automatic);
    }

    #[test]
    fn broken_files_are_kept_one_by_one() {
        let folder = Folder::new("broken");
        let mut store = Store::new(&folder.0);
        fs::create_dir_all(&folder.0).unwrap();
        for (number, bytes) in [(1, &b"games = 3"[..]), (2, &[0xFF, 0xFE][..])] {
            fs::write(store.file(), bytes).unwrap();
            let kept = folder.0.join(format!("profiles.broken-{number}.toml"));
            let loaded = store.load();
            assert_eq!((loaded.config, loaded.broken), (Config::default(), Some(kept.clone())));
            assert_eq!(fs::read(kept).unwrap(), bytes);
            store.save(&Config::default()).unwrap();
        }
    }

    #[test]
    fn a_file_that_cannot_be_moved_aside_is_never_overwritten() {
        let folder = Folder::new("blocked");
        let mut store = Store::new(&folder.0);
        // Windows refuses to rename a folder while a file in it is open, just like a file that another program holds.
        fs::create_dir_all(store.file()).unwrap();
        let _held = File::create(store.file().join("held")).unwrap();
        assert_eq!(store.load().broken, Some(store.file()));
        assert!(store.save(&Config::default()).is_err());
    }
}
