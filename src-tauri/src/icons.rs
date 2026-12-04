//! Reads each browser's own app icon so the picker can show it, converted
//! to PNG once with macOS `sips` and kept in Browzy's cache folder.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Where `CFBundleIconFile` points inside the app. The name comes from the
/// app's Info.plist, so anything that could leave Resources is refused.
pub fn icns_path(app: &Path, icon_file: &str) -> Option<PathBuf> {
    let name = icon_file.trim();
    if name.is_empty() || name.contains('/') || name.starts_with('.') {
        return None;
    }
    let file = if Path::new(name).extension().is_some() {
        name.to_string()
    } else {
        format!("{name}.icns")
    };
    Some(app.join("Contents/Resources").join(file))
}

fn icon_file_name(app: &Path) -> Option<String> {
    let output = Command::new("/usr/bin/plutil")
        .args(["-extract", "CFBundleIconFile", "raw", "-o", "-"])
        .arg(app.join("Contents/Info.plist"))
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// `id` is a catalog id from `browsers::KNOWN`, safe as a file name.
pub fn png(app: &Path, id: &str, cache_dir: &Path) -> Result<Vec<u8>, String> {
    let cached = cache_dir.join(format!("{id}.png"));
    if let Ok(bytes) = std::fs::read(&cached) {
        return Ok(bytes);
    }
    let icns = icon_file_name(app)
        .and_then(|name| icns_path(app, &name))
        .filter(|path| path.exists())
        .ok_or_else(|| format!("no icon found for {id}"))?;
    std::fs::create_dir_all(cache_dir).map_err(|e| e.to_string())?;
    let output = Command::new("/usr/bin/sips")
        .args(["-s", "format", "png", "-Z", "128"])
        .arg(&icns)
        .arg("--out")
        .arg(&cached)
        .output()
        .map_err(|e| format!("could not run sips: {e}"))?;
    if !output.status.success() {
        return Err(format!("could not convert the icon for {id}"));
    }
    std::fs::read(&cached).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_icns_when_the_plist_name_has_no_extension() {
        assert_eq!(
            icns_path(Path::new("/Applications/Brave Browser.app"), "app"),
            Some(PathBuf::from("/Applications/Brave Browser.app/Contents/Resources/app.icns"))
        );
    }

    #[test]
    fn keeps_an_existing_extension() {
        assert_eq!(
            icns_path(Path::new("/A.app"), "AppIcon.icns"),
            Some(PathBuf::from("/A.app/Contents/Resources/AppIcon.icns"))
        );
    }

    #[test]
    fn refuses_names_that_leave_resources() {
        let app = Path::new("/A.app");
        assert_eq!(icns_path(app, "../../../etc/x"), None);
        assert_eq!(icns_path(app, ".."), None);
        assert_eq!(icns_path(app, "  "), None);
    }
}
