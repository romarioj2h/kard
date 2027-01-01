//! Persistent application storage paths and atomic file writes.

use std::fs::{self, File};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Platform application data root (the parent of Kard's `kard` data dir).
pub fn data_home() -> PathBuf {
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
    base.unwrap_or_else(std::env::temp_dir)
}

/// User's home directory, used for export/import `~` path expansion.
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

/// Expands a leading `~/` in user-supplied paths.
pub fn expand_user_path(input: &str) -> PathBuf {
    let trimmed = input.trim();
    if trimmed == "~" {
        if let Some(home) = home_dir() {
            return home;
        }
    } else if let Some(rest) = trimmed.strip_prefix("~/") {
        if let Some(home) = home_dir() {
            return home.join(rest);
        }
    }
    let path = PathBuf::from(trimmed);
    if path.is_absolute() || trimmed.is_empty() {
        path
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(&path))
            .unwrap_or(path)
    }
}

/// Base directory for Kard's persistent data.
pub fn data_dir() -> PathBuf {
    data_home().join("kard")
}

pub fn state_path() -> PathBuf {
    data_dir().join("state.json")
}

pub fn archive_path() -> PathBuf {
    data_dir().join("archive.json")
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

/// Saves a JSON value with a synced temp file + atomic rename, keeping the
/// previous valid JSON file as a `.bak` sibling.
pub fn save_json_with_backup<T: Serialize + DeserializeOwned>(
    path: &Path,
    value: &T,
) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|err| format!("Could not serialize state: {err}"))?;
    if let Ok(existing) = fs::read_to_string(path) {
        if serde_json::from_str::<T>(&existing).is_ok() {
            let backup_path = backup_path_for(path);
            if let Err(err) = atomic_write(&backup_path, existing.as_bytes()) {
                eprintln!(
                    "Kard: could not back up state to {}: {err}",
                    backup_path.display()
                );
            }
        }
    }
    atomic_write(path, json.as_bytes())
}

/// Loads a JSON value, falling back to (and repairing from) its `.bak` sibling.
pub fn load_json_with_backup<T: DeserializeOwned>(
    path: &Path,
    validate: impl Fn(&T) -> bool,
) -> Option<T> {
    let try_read = |candidate: &Path| -> Option<T> {
        let raw = fs::read_to_string(candidate).ok()?;
        let value: T = serde_json::from_str(&raw).ok()?;
        validate(&value).then_some(value)
    };
    let mut value = try_read(path);
    if value.is_none() {
        let backup_path = backup_path_for(path);
        if let Some(backup) = try_read(&backup_path) {
            if let Ok(bytes) = fs::read(&backup_path) {
                let _ = atomic_write(path, &bytes);
            }
            value = Some(backup);
        }
    }
    value
}
