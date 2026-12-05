//! The user's own taskbar auto-hide setting, saved before the dock changes it.
//!
//! Written once, the first time the dock takes the taskbar over, and removed
//! only after the setting is put back. If the dock dies and starts again, the
//! auto-hide it turned on itself is never mistaken for the user's choice.

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// `%LOCALAPPDATA%\ModernDock\taskbar-original`.
#[must_use]
pub fn default_path() -> PathBuf {
    PathBuf::from(env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("ModernDock")
        .join("taskbar-original")
}

/// The saved auto-hide setting: `Ok(None)` when nothing is saved.
/// A file with unexpected content is an error, never a guess.
pub fn read(path: &Path) -> io::Result<Option<bool>> {
    match fs::read_to_string(path) {
        Ok(text) => match text.trim() {
            "1" => Ok(Some(true)),
            "0" => Ok(Some(false)),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "taskbar backup holds neither 0 nor 1",
            )),
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Saves `autohide` unless a backup already exists, and flushes it to disk
/// before returning. The caller must not touch the taskbar if this fails.
pub fn save_once(path: &Path, autohide: bool) -> io::Result<()> {
    if read(path)?.is_some() {
        return Ok(());
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(if autohide { b"1" } else { b"0" })?;
    file.sync_all()
}

/// Deletes the backup. A missing file counts as success.
pub fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unique file in the temp folder, deleted when dropped.
    struct TempFile(PathBuf);

    impl TempFile {
        fn new(name: &str) -> Self {
            let path = env::temp_dir()
                .join(format!("modern-dock-test-{}-{name}", std::process::id()))
                .join("taskbar-original");
            let _ = fs::remove_file(&path);
            Self(path)
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
            if let Some(folder) = self.0.parent() {
                let _ = fs::remove_dir(folder);
            }
        }
    }

    #[test]
    fn nothing_saved_reads_as_none() -> io::Result<()> {
        let file = TempFile::new("none");
        assert_eq!(read(&file.0)?, None);
        Ok(())
    }

    #[test]
    fn first_save_wins() -> io::Result<()> {
        let file = TempFile::new("first");
        save_once(&file.0, false)?;
        save_once(&file.0, true)?;
        assert_eq!(read(&file.0)?, Some(false));
        Ok(())
    }

    #[test]
    fn remove_then_read_is_none_and_remove_twice_is_fine() -> io::Result<()> {
        let file = TempFile::new("remove");
        save_once(&file.0, true)?;
        remove(&file.0)?;
        remove(&file.0)?;
        assert_eq!(read(&file.0)?, None);
        Ok(())
    }

    #[test]
    fn garbage_is_an_error() -> io::Result<()> {
        let file = TempFile::new("garbage");
        if let Some(folder) = file.0.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&file.0, "maybe")?;
        assert!(read(&file.0).is_err());
        assert!(save_once(&file.0, true).is_err());
        Ok(())
    }
}
