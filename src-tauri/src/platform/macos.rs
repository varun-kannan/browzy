//! macOS: browsers live in /Applications as .app bundles, links go through
//! `/usr/bin/open`, icons are converted with `sips`, and the default
//! browser is read from Launch Services' settings.

use crate::browsers::{read_profiles, Engine, Installed};
use crate::launch;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;
use url::Url;

struct Known {
    id: &'static str,
    name: &'static str,
    app: &'static str,
    engine: Engine,
    /// Folder under ~/Library/Application Support that holds `Local State`
    /// (Chromium) or `profiles.ini` (Gecko).
    data_dir: Option<&'static str>,
    private_flag: Option<&'static str>,
}

const fn chromium(
    id: &'static str,
    name: &'static str,
    app: &'static str,
    data_dir: &'static str,
) -> Known {
    Known {
        id,
        name,
        app,
        engine: Engine::Chromium,
        data_dir: Some(data_dir),
        private_flag: Some("--incognito"),
    }
}

const fn gecko(
    id: &'static str,
    name: &'static str,
    app: &'static str,
    data_dir: Option<&'static str>,
    private_flag: Option<&'static str>,
) -> Known {
    Known {
        id,
        name,
        app,
        engine: Engine::Gecko,
        data_dir,
        private_flag,
    }
}

const fn plain(id: &'static str, name: &'static str, app: &'static str) -> Known {
    Known {
        id,
        name,
        app,
        engine: Engine::Plain,
        data_dir: None,
        private_flag: None,
    }
}

// Data folders for Chrome and Brave were checked on a real Mac; the rest
// follow each vendor's usual layout and are unconfirmed. A wrong folder only
// hides profiles: the browser still appears and opens links.
const KNOWN: &[Known] = &[
    chromium("chrome", "Chrome", "Google Chrome.app", "Google/Chrome"),
    chromium("chrome-beta", "Chrome Beta", "Google Chrome Beta.app", "Google/Chrome Beta"),
    chromium("chrome-dev", "Chrome Dev", "Google Chrome Dev.app", "Google/Chrome Dev"),
    chromium("chrome-canary", "Chrome Canary", "Google Chrome Canary.app", "Google/Chrome Canary"),
    chromium("chromium", "Chromium", "Chromium.app", "Chromium"),
    Known {
        private_flag: Some("--inprivate"),
        ..chromium("edge", "Edge", "Microsoft Edge.app", "Microsoft Edge")
    },
    Known {
        private_flag: Some("--inprivate"),
        ..chromium("edge-beta", "Edge Beta", "Microsoft Edge Beta.app", "Microsoft Edge Beta")
    },
    Known {
        private_flag: Some("--inprivate"),
        ..chromium("edge-dev", "Edge Dev", "Microsoft Edge Dev.app", "Microsoft Edge Dev")
    },
    chromium("brave", "Brave", "Brave Browser.app", "BraveSoftware/Brave-Browser"),
    chromium("brave-beta", "Brave Beta", "Brave Browser Beta.app", "BraveSoftware/Brave-Browser-Beta"),
    chromium("brave-nightly", "Brave Nightly", "Brave Browser Nightly.app", "BraveSoftware/Brave-Browser-Nightly"),
    chromium("vivaldi", "Vivaldi", "Vivaldi.app", "Vivaldi"),
    Known {
        private_flag: Some("--private"),
        ..chromium("opera", "Opera", "Opera.app", "com.operasoftware.Opera")
    },
    Known {
        private_flag: Some("--private"),
        ..chromium("opera-gx", "Opera GX", "Opera GX.app", "com.operasoftware.OperaGX")
    },
    Known {
        id: "dia",
        name: "Dia",
        app: "Dia.app",
        engine: Engine::Dia,
        data_dir: None,
        private_flag: None,
    },
    chromium("arc", "Arc", "Arc.app", "Arc/User Data"),
    chromium("comet", "Comet", "Comet.app", "Comet"),
    chromium("thorium", "Thorium", "Thorium.app", "Thorium"),
    chromium("helium", "Helium", "Helium.app", "net.imput.helium"),
    chromium("yandex", "Yandex", "Yandex.app", "Yandex/YandexBrowser"),
    gecko("firefox", "Firefox", "Firefox.app", Some("Firefox"), Some("-private-window")),
    gecko("firefox-dev", "Firefox Developer Edition", "Firefox Developer Edition.app", Some("Firefox"), Some("-private-window")),
    gecko("firefox-nightly", "Firefox Nightly", "Firefox Nightly.app", Some("Firefox"), Some("-private-window")),
    gecko("zen", "Zen", "Zen.app", Some("zen"), Some("-private-window")),
    gecko("librewolf", "LibreWolf", "LibreWolf.app", Some("librewolf"), Some("-private-window")),
    gecko("waterfox", "Waterfox", "Waterfox.app", Some("Waterfox"), Some("-private-window")),
    gecko("floorp", "Floorp", "Floorp.app", Some("Floorp"), Some("-private-window")),
    gecko("mullvad", "Mullvad Browser", "Mullvad Browser.app", None, None),
    gecko("tor", "Tor Browser", "Tor Browser.app", None, None),
    plain("safari", "Safari", "Safari.app"),
    plain("safari-tp", "Safari Technology Preview", "Safari Technology Preview.app"),
    plain("orion", "Orion", "Orion.app"),
    plain("duckduckgo", "DuckDuckGo", "DuckDuckGo.app"),
];


pub fn discover(home: &Path) -> Vec<Installed> {
    let app_dirs = [PathBuf::from("/Applications"), home.join("Applications")];
    let support = home.join("Library/Application Support");
    KNOWN
        .iter()
        .filter_map(|known| {
            let app_path = app_dirs
                .iter()
                .map(|dir| dir.join(known.app))
                .find(|path| path.exists())?;
            let profiles = match known.engine {
                Engine::Dia => crate::dia::profiles(),
                _ => known
                    .data_dir
                    .map(|dir| read_profiles(known.engine, &support.join(dir)))
                    .unwrap_or_default(),
            };
            Some(Installed::new(
                known.id,
                known.name,
                known.engine,
                known.private_flag,
                app_path,
                profiles,
            ))
        })
        .collect()
}

pub fn open(browser: &Installed, profile: Option<&str>, private: bool, url: &Url) -> Result<(), String> {
    let args = launch::open_args(browser, profile, private, url)?;
    if let (Engine::Dia, Some(p)) = (browser.engine, profile) {
        crate::dia::focus_profile(p)?;
    }
    if browser.engine == Engine::Dia && private {
        return crate::dia::open_private(url.as_str());
    }
    let status = Command::new("/usr/bin/open")
        .args(&args)
        .status()
        .map_err(|e| format!("could not start {}: {e}", browser.name))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{} did not open the link", browser.name))
    }
}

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

/// The browser's app icon as a 128px PNG, converted once and cached. `id` is
/// a catalog id, safe as a file name.
pub fn icon_png(browser: &Installed, cache_dir: &Path) -> Result<Vec<u8>, String> {
    let id = &browser.id;
    let app = browser.app_path.as_path();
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

const BUNDLE_ID: &str = "com.varun.browzy";

/// The app Launch Services sends `scheme` links to, from its settings as
/// JSON. Missing means the system default (Safari).
fn handler_for(json: &str, scheme: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    value
        .get("LSHandlers")?
        .as_array()?
        .iter()
        .find(|h| h.get("LSHandlerURLScheme").and_then(|s| s.as_str()) == Some(scheme))?
        .get("LSHandlerRoleAll")?
        .as_str()
        .map(str::to_string)
}

/// Whether Browzy handles web links. None when the settings can't be read.
pub fn is_default(app: &AppHandle) -> Option<bool> {
    let home = app.path().home_dir().ok()?;
    let plist = home.join("Library/Preferences/com.apple.LaunchServices/com.apple.launchservices.secure.plist");
    let output = Command::new("/usr/bin/plutil")
        .args(["-convert", "json", "-o", "-"])
        .arg(plist)
        .output()
        .ok()?;
    if !output.status.success() {
        return Some(false);
    }
    let json = String::from_utf8_lossy(&output.stdout);
    Some(handler_for(&json, "http").is_some_and(|id| id.eq_ignore_ascii_case(BUNDLE_ID)))
}

pub fn setup(_app: &AppHandle) {}

/// macOS lets only the user pick the default browser, in Desktop & Dock
/// settings, so this opens that page.
pub fn make_default(app: &AppHandle) -> Result<(), String> {
    app.opener()
        .open_url("x-apple.systempreferences:com.apple.Desktop-Settings.extension", None::<&str>)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_http_handler() {
        let json = r#"{"LSHandlers":[
            {"LSHandlerURLScheme":"mailto","LSHandlerRoleAll":"com.apple.mail"},
            {"LSHandlerURLScheme":"http","LSHandlerRoleAll":"com.varun.browzy"}
        ]}"#;
        assert_eq!(handler_for(json, "http").as_deref(), Some("com.varun.browzy"));
        assert_eq!(handler_for(json, "https"), None);
        assert_eq!(handler_for("not json", "http"), None);
    }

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
