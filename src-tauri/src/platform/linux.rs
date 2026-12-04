//! Linux: browsers are found through their desktop entries (including
//! Flatpak and Snap ones), started directly with the entry's command, and
//! made default through the deep-link plugin's `xdg-mime` registration.
//!
//! The desktop ids and profile folders below are the common ones for each
//! browser's distro package, Flatpak and Snap.

use crate::browsers::{read_profiles, Engine, Installed};
use crate::launch;
use crate::platform::desktop_entry;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tauri::AppHandle;
use tauri_plugin_deep_link::DeepLinkExt;
use url::Url;

struct Known {
    id: &'static str,
    name: &'static str,
    engine: Engine,
    /// Desktop entry ids, most common first.
    desktop: &'static [&'static str],
    /// Profile folders under the home folder, matching `desktop` where a
    /// Flatpak or Snap keeps its own.
    data: &'static [&'static str],
    private_flag: Option<&'static str>,
}

const INCOGNITO: Option<&str> = Some("--incognito");
const PRIVATE_WINDOW: Option<&str> = Some("-private-window");

const KNOWN: &[Known] = &[
    Known {
        id: "chrome",
        name: "Chrome",
        engine: Engine::Chromium,
        desktop: &["google-chrome.desktop", "com.google.Chrome.desktop"],
        data: &[".config/google-chrome", ".var/app/com.google.Chrome/config/google-chrome"],
        private_flag: INCOGNITO,
    },
    Known {
        id: "chrome-beta",
        name: "Chrome Beta",
        engine: Engine::Chromium,
        desktop: &["google-chrome-beta.desktop"],
        data: &[".config/google-chrome-beta"],
        private_flag: INCOGNITO,
    },
    Known {
        id: "chromium",
        name: "Chromium",
        engine: Engine::Chromium,
        desktop: &[
            "chromium.desktop",
            "chromium-browser.desktop",
            "org.chromium.Chromium.desktop",
            "chromium_chromium.desktop",
        ],
        data: &[
            ".config/chromium",
            ".config/chromium",
            ".var/app/org.chromium.Chromium/config/chromium",
            "snap/chromium/common/chromium",
        ],
        private_flag: INCOGNITO,
    },
    Known {
        id: "edge",
        name: "Edge",
        engine: Engine::Chromium,
        desktop: &["microsoft-edge.desktop", "com.microsoft.Edge.desktop"],
        data: &[".config/microsoft-edge", ".var/app/com.microsoft.Edge/config/microsoft-edge"],
        private_flag: Some("--inprivate"),
    },
    Known {
        id: "brave",
        name: "Brave",
        engine: Engine::Chromium,
        desktop: &["brave-browser.desktop", "com.brave.Browser.desktop", "brave_brave.desktop"],
        data: &[
            ".config/BraveSoftware/Brave-Browser",
            ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser",
            "snap/brave/current/.config/BraveSoftware/Brave-Browser",
        ],
        private_flag: INCOGNITO,
    },
    Known {
        id: "vivaldi",
        name: "Vivaldi",
        engine: Engine::Chromium,
        desktop: &["vivaldi-stable.desktop", "com.vivaldi.Vivaldi.desktop"],
        data: &[".config/vivaldi", ".var/app/com.vivaldi.Vivaldi/config/vivaldi"],
        private_flag: INCOGNITO,
    },
    Known {
        id: "opera",
        name: "Opera",
        engine: Engine::Chromium,
        desktop: &["opera.desktop", "com.opera.Opera.desktop"],
        data: &[],
        private_flag: Some("--private"),
    },
    Known {
        id: "firefox",
        name: "Firefox",
        engine: Engine::Gecko,
        desktop: &[
            "firefox.desktop",
            "org.mozilla.firefox.desktop",
            "firefox_firefox.desktop",
            "firefox-esr.desktop",
        ],
        data: &[
            ".mozilla/firefox",
            ".var/app/org.mozilla.firefox/.mozilla/firefox",
            "snap/firefox/common/.mozilla/firefox",
            ".mozilla/firefox",
        ],
        private_flag: PRIVATE_WINDOW,
    },
    Known {
        id: "firefox-dev",
        name: "Firefox Developer Edition",
        engine: Engine::Gecko,
        desktop: &["firefox-developer-edition.desktop"],
        data: &[".mozilla/firefox"],
        private_flag: PRIVATE_WINDOW,
    },
    Known {
        id: "librewolf",
        name: "LibreWolf",
        engine: Engine::Gecko,
        desktop: &["librewolf.desktop", "io.gitlab.librewolf-community.desktop"],
        data: &[".librewolf", ".var/app/io.gitlab.librewolf-community/.librewolf"],
        private_flag: PRIVATE_WINDOW,
    },
    Known {
        id: "zen",
        name: "Zen",
        engine: Engine::Gecko,
        desktop: &["zen.desktop", "app.zen_browser.zen.desktop"],
        data: &[".zen", ".var/app/app.zen_browser.zen/.zen"],
        private_flag: PRIVATE_WINDOW,
    },
    Known {
        id: "epiphany",
        name: "GNOME Web",
        engine: Engine::Plain,
        desktop: &["org.gnome.Epiphany.desktop"],
        data: &[],
        private_flag: None,
    },
];

/// Folders that hold desktop entries and icons, per the XDG base directory
/// spec, plus the Flatpak and Snap export folders in case the session did
/// not add them.
fn data_dirs(home: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"))];
    let system = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    dirs.extend(system.split(':').filter(|d| !d.is_empty()).map(PathBuf::from));
    dirs.extend([
        home.join(".local/share/flatpak/exports/share"),
        PathBuf::from("/var/lib/flatpak/exports/share"),
        PathBuf::from("/var/lib/snapd/desktop"),
    ]);
    dirs.dedup();
    dirs
}

pub fn discover(home: &Path) -> Vec<Installed> {
    let dirs = data_dirs(home);
    KNOWN
        .iter()
        .filter_map(|known| {
            let (index, entry) = known.desktop.iter().enumerate().find_map(|(i, id)| {
                dirs.iter()
                    .find_map(|dir| std::fs::read_to_string(dir.join("applications").join(id)).ok())
                    .and_then(|text| desktop_entry::parse(&text))
                    .map(|entry| (i, entry))
            })?;
            let profiles = known
                .data
                .get(index)
                .or(known.data.first())
                .map(|dir| read_profiles(known.engine, &home.join(dir)))
                .unwrap_or_default();
            let mut browser = Installed::new(
                known.id,
                known.name,
                known.engine,
                known.private_flag,
                PathBuf::from(entry.program),
                profiles,
            );
            browser.command = entry.args;
            browser.icon = entry.icon;
            Some(browser)
        })
        .collect()
}

pub fn open(browser: &Installed, profile: Option<&str>, private: bool, url: &Url) -> Result<(), String> {
    let args = launch::direct_args(browser, profile, private, url)?;
    let mut child = Command::new(&browser.app_path)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("could not start {}: {e}", browser.name))?;
    // A browser that was not running stays in the foreground; wait on it in
    // the background so it is reaped when it exits.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// A PNG for the desktop entry's icon: an absolute path, or a name looked up
/// in the hicolor theme and pixmaps. SVG-only icons fall back to initials.
pub fn icon_png(browser: &Installed, _cache_dir: &Path) -> Result<Vec<u8>, String> {
    let missing = || format!("no icon found for {}", browser.id);
    let icon = browser.icon.as_deref().ok_or_else(missing)?;
    if Path::new(icon).is_absolute() {
        if !icon.ends_with(".png") {
            return Err(missing());
        }
        return std::fs::read(icon).map_err(|_| missing());
    }
    if icon.contains('/') || icon.starts_with('.') {
        return Err(missing());
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let file = format!("{icon}.png");
    for dir in data_dirs(&home) {
        for size in ["256x256", "128x128", "512x512", "96x96", "64x64", "48x48"] {
            let path = dir.join("icons/hicolor").join(size).join("apps").join(&file);
            if let Ok(bytes) = std::fs::read(path) {
                return Ok(bytes);
            }
        }
        if let Ok(bytes) = std::fs::read(dir.join("pixmaps").join(&file)) {
            return Ok(bytes);
        }
    }
    Err(missing())
}

pub fn setup(_app: &AppHandle) {}

pub fn is_default(app: &AppHandle) -> Option<bool> {
    app.deep_link().is_registered("http").ok()
}

/// Writes a desktop entry for Browzy and makes it the `xdg-mime` default for
/// web links.
pub fn make_default(app: &AppHandle) -> Result<(), String> {
    for scheme in ["http", "https"] {
        app.deep_link().register(scheme).map_err(|e| e.to_string())?;
    }
    Ok(())
}
