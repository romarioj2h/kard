//! Persistent application storage paths and atomic file writes.

use std::fs::{self, File};
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// Base directory for Kard's persistent data.
pub fn data_dir() -> PathBuf {
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
        })
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".local").join("share"))
            })
    };
    base.unwrap_or_else(std::env::temp_dir).join("kard")
}

pub fn state_path() -> PathBuf {
    data_dir().join("state.json")
}

pub fn backup_path_for(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".bak");
    PathBuf::from(name)
}

/// Directory for pasted/imported image files referenced from descriptions.
pub fn images_dir() -> PathBuf {
    data_dir().join("images")
}

/// Writes `bytes` to `path` through a synced temporary file and rename.
///
/// This prevents a crash mid-write from leaving a truncated state file.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "Storage path has no parent directory".to_owned())?;
    fs::create_dir_all(parent).map_err(|err| format!("Could not create data folder: {err}"))?;

    let mut temp_name = path.as_os_str().to_os_string();
    temp_name.push(".tmp");
    let temp_path = PathBuf::from(temp_name);

    {
        let mut file =
            File::create(&temp_path).map_err(|err| format!("Could not create temp file: {err}"))?;
        file.write_all(bytes)
            .map_err(|err| format!("Could not write state: {err}"))?;
        file.sync_all()
            .map_err(|err| format!("Could not sync state: {err}"))?;
    }

    if fs::rename(&temp_path, path).is_err() {
        let _ = fs::remove_file(path);
        fs::rename(&temp_path, path)
            .map_err(|err| format!("Could not replace state file: {err}"))?;
    }

    if let Ok(dir) = File::open(parent) {
        let _ = dir.sync_all();
    }
    Ok(())
}
