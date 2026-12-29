use std::path::Path;

use crate::{storage, theme};

pub(crate) fn install_linux_desktop_integration() {
    if !cfg!(target_os = "linux") {
        return;
    }
    let Ok(icon_png) = theme::app_icon_png(256) else {
        return;
    };
    let data_home = storage::data_home();
    let icon_path = storage::data_dir().join("kard.png");
    if let Err(err) = write_if_changed(&icon_path, &icon_png) {
        eprintln!("Kard: could not write app icon: {err}");
    }
    let hicolor_path = data_home
        .join("icons")
        .join("hicolor")
        .join("256x256")
        .join("apps")
        .join("kard.png");
    let _ = write_if_changed(&hicolor_path, &icon_png);

    let exec_path = std::env::current_exe().unwrap_or_else(|_| "kard".into());
    let desktop_path = data_home.join("applications").join("kard.desktop");
    let desktop = format!(
        "[Desktop Entry]\nType=Application\nVersion=1.0\nName=Kard\nComment=Lists & cards\nExec={}\nIcon={}\nTerminal=false\nCategories=Office;Utility;\nStartupWMClass=kard\n",
        desktop_quote(&exec_path.to_string_lossy()),
        icon_path.to_string_lossy()
    );
    if let Err(err) = write_if_changed(&desktop_path, desktop.as_bytes()) {
        eprintln!("Kard: could not write desktop entry: {err}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if let Ok(metadata) = std::fs::metadata(&desktop_path) {
            let mut permissions = metadata.permissions();
            permissions.set_mode(0o755);
            let _ = std::fs::set_permissions(&desktop_path, permissions);
        }
    }
}

pub(crate) fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Ok(existing) = std::fs::read(path) {
        if existing == bytes {
            return Ok(());
        }
    }
    storage::atomic_write(path, bytes)
}

pub(crate) fn desktop_quote(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('`', "\\`")
        .replace('$', "\\$");
    format!("\"{escaped}\"")
}
