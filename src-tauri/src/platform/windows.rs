//! Windows: browsers are the ones registered under StartMenuInternet, they
//! are started directly, icons come from the program through PowerShell,
//! and Browzy registers itself so Default apps can offer it.

use crate::browsers::{read_profiles, Engine, Installed};
use crate::launch;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;
use url::Url;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

struct Known {
    id: &'static str,
    name: &'static str,
    /// Program file name, lower case.
    exe: &'static str,
    /// Set when several browsers share a program name; matched against the
    /// lower-case install path.
    path_has: Option<&'static str>,
    engine: Engine,
    /// Profile folder: (environment variable, path under it).
    data: Option<(&'static str, &'static str)>,
    private_flag: Option<&'static str>,
}

const fn chromium(
    id: &'static str,
    name: &'static str,
    exe: &'static str,
    path_has: Option<&'static str>,
    data: &'static str,
) -> Known {
    Known {
        id,
        name,
        exe,
        path_has,
        engine: Engine::Chromium,
        data: Some(("LOCALAPPDATA", data)),
        private_flag: Some("--incognito"),
    }
}

const fn gecko(
    id: &'static str,
    name: &'static str,
    exe: &'static str,
    path_has: Option<&'static str>,
    data: &'static str,
) -> Known {
    Known {
        id,
        name,
        exe,
        path_has,
        engine: Engine::Gecko,
        data: Some(("APPDATA", data)),
        private_flag: Some("-private-window"),
    }
}

// Install folders and profile folders are the usual ones for each browser's
// own installer.
const KNOWN: &[Known] = &[
    chromium("chrome-canary", "Chrome Canary", "chrome.exe", Some("chrome sxs"), "Google\\Chrome SxS\\User Data"),
    chromium("chrome-beta", "Chrome Beta", "chrome.exe", Some("chrome beta"), "Google\\Chrome Beta\\User Data"),
    chromium("chromium", "Chromium", "chrome.exe", Some("chromium"), "Chromium\\User Data"),
    chromium("chrome", "Chrome", "chrome.exe", None, "Google\\Chrome\\User Data"),
    Known {
        private_flag: Some("--inprivate"),
        ..chromium("edge", "Edge", "msedge.exe", None, "Microsoft\\Edge\\User Data")
    },
    chromium("brave", "Brave", "brave.exe", None, "BraveSoftware\\Brave-Browser\\User Data"),
    chromium("vivaldi", "Vivaldi", "vivaldi.exe", None, "Vivaldi\\User Data"),
    Known {
        data: None,
        private_flag: Some("--private"),
        ..chromium("opera", "Opera", "opera.exe", None, "")
    },
    Known {
        data: None,
        private_flag: Some("--private"),
        ..chromium("opera", "Opera", "launcher.exe", Some("opera"), "")
    },
    gecko("firefox-dev", "Firefox Developer Edition", "firefox.exe", Some("developer edition"), "Mozilla\\Firefox"),
    gecko("firefox-nightly", "Firefox Nightly", "firefox.exe", Some("nightly"), "Mozilla\\Firefox"),
    gecko("firefox", "Firefox", "firefox.exe", None, "Mozilla\\Firefox"),
    gecko("librewolf", "LibreWolf", "librewolf.exe", None, "librewolf"),
    gecko("zen", "Zen", "zen.exe", None, "zen"),
    gecko("waterfox", "Waterfox", "waterfox.exe", None, "Waterfox"),
    gecko("floorp", "Floorp", "floorp.exe", None, "Floorp"),
];

const CLIENTS: &str = "Software\\Clients\\StartMenuInternet";
const APP_NAME: &str = "Browzy";
const PROG_ID: &str = "BrowzyURL";

/// The program in a `shell\open\command` value: the quoted part, or the
/// text up to the first space.
fn program_in(command: &str) -> Option<PathBuf> {
    let command = command.trim();
    let program = match command.strip_prefix('"') {
        Some(rest) => rest.split('"').next()?,
        None => command.split(' ').next()?,
    };
    (!program.is_empty()).then(|| PathBuf::from(program))
}

/// A catalog id made from a registry key name, for browsers Browzy does not
/// know: lower-case letters, digits and dashes only, so it is safe as a file
/// name.
fn id_for(key: &str) -> String {
    let id: String = key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    format!("win-{}", id.trim_matches('-'))
}

fn known_for(exe: &Path) -> Option<&'static Known> {
    let file = exe.file_name()?.to_string_lossy().to_lowercase();
    let path = exe.to_string_lossy().to_lowercase();
    KNOWN
        .iter()
        .find(|k| k.exe == file && k.path_has.is_none_or(|part| path.contains(part)))
}

/// Registered browsers: (key name, display name, program).
fn registered() -> Vec<(String, String, PathBuf)> {
    let roots = [
        (HKEY_CURRENT_USER, CLIENTS.to_string()),
        (HKEY_LOCAL_MACHINE, CLIENTS.to_string()),
        (HKEY_LOCAL_MACHINE, "Software\\WOW6432Node\\Clients\\StartMenuInternet".to_string()),
    ];
    let mut found = Vec::new();
    for (hive, path) in roots {
        let Ok(clients) = RegKey::predef(hive).open_subkey(&path) else {
            continue;
        };
        for key in clients.enum_keys().flatten() {
            let Ok(entry) = clients.open_subkey(&key) else {
                continue;
            };
            let name: String = entry.get_value("").unwrap_or_else(|_| key.clone());
            let program = entry
                .open_subkey("shell\\open\\command")
                .and_then(|c| c.get_value::<String, _>(""))
                .ok()
                .and_then(|c| program_in(&c));
            if let Some(program) = program.filter(|p| p.exists()) {
                found.push((key, name, program));
            }
        }
    }
    found
}

pub fn discover(_home: &Path) -> Vec<Installed> {
    let own = std::env::current_exe().ok();
    let mut browsers: Vec<Installed> = Vec::new();
    for (key, name, program) in registered() {
        if key == APP_NAME || own.as_deref() == Some(program.as_path()) {
            continue;
        }
        let browser = match known_for(&program) {
            Some(known) => {
                let profiles = known
                    .data
                    .and_then(|(var, dir)| std::env::var_os(var).map(|base| PathBuf::from(base).join(dir)))
                    .map(|dir| read_profiles(known.engine, &dir))
                    .unwrap_or_default();
                Installed::new(known.id, known.name, known.engine, known.private_flag, program, profiles)
            }
            None => Installed::new(&id_for(&key), &name, Engine::Plain, None, program, Vec::new()),
        };
        // The same browser can be registered for the user and the machine.
        if !browsers.iter().any(|b| b.id == browser.id) {
            browsers.push(browser);
        }
    }
    let order = |b: &Installed| KNOWN.iter().position(|k| k.id == b.id).unwrap_or(KNOWN.len());
    browsers.sort_by_key(order);
    browsers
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
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

const ICON_SCRIPT: &str = r#"param([string]$Exe, [string]$Out)
Add-Type -AssemblyName System.Drawing
$icon = [System.Drawing.Icon]::ExtractAssociatedIcon($Exe)
$icon.ToBitmap().Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
"#;

/// The program's icon as a PNG, extracted once and cached. The paths go to
/// PowerShell as separate arguments to a script file, never as code.
pub fn icon_png(browser: &Installed, cache_dir: &Path) -> Result<Vec<u8>, String> {
    let cached = cache_dir.join(format!("{}.png", browser.id));
    if let Ok(bytes) = std::fs::read(&cached) {
        return Ok(bytes);
    }
    std::fs::create_dir_all(cache_dir).map_err(|e| e.to_string())?;
    let script = cache_dir.join("icon.ps1");
    std::fs::write(&script, ICON_SCRIPT).map_err(|e| e.to_string())?;
    let status = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .arg("-Exe")
        .arg(&browser.app_path)
        .arg("-Out")
        .arg(&cached)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("could not run PowerShell: {e}"))?;
    if !status.success() {
        return Err(format!("could not extract the icon for {}", browser.id));
    }
    std::fs::read(&cached).map_err(|e| e.to_string())
}

fn set(key: &str, name: &str, value: &str) -> std::io::Result<()> {
    let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(key)?;
    k.set_value(name, &value)
}

/// Registers Browzy for the current user as a browser that handles http and
/// https, so it shows up in Default apps. Choosing it stays with the user.
fn register() -> std::io::Result<()> {
    let exe = std::env::current_exe()?.display().to_string();
    let client = format!("{CLIENTS}\\{APP_NAME}");
    let caps = format!("{client}\\Capabilities");
    let icon = format!("{exe},0");
    set(&client, "", APP_NAME)?;
    set(&format!("{client}\\DefaultIcon"), "", &icon)?;
    set(&format!("{client}\\shell\\open\\command"), "", &format!("\"{exe}\""))?;
    set(&caps, "ApplicationName", APP_NAME)?;
    set(&caps, "ApplicationDescription", "Choose a browser for each link")?;
    set(&caps, "ApplicationIcon", &icon)?;
    set(&format!("{caps}\\StartMenu"), "StartMenuInternet", APP_NAME)?;
    for scheme in ["http", "https"] {
        set(&format!("{caps}\\URLAssociations"), scheme, PROG_ID)?;
    }
    let class = format!("Software\\Classes\\{PROG_ID}");
    set(&class, "", "Browzy link")?;
    set(&format!("{class}\\DefaultIcon"), "", &icon)?;
    set(&format!("{class}\\shell\\open\\command"), "", &format!("\"{exe}\" \"%1\""))?;
    set("Software\\RegisteredApplications", APP_NAME, &caps)
}

pub fn setup(_app: &AppHandle) {
    let _ = register();
}

pub fn is_default(_app: &AppHandle) -> Option<bool> {
    let choice = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\http\\UserChoice")
        .ok();
    let Some(choice) = choice else {
        return Some(false);
    };
    Some(choice.get_value::<String, _>("ProgId").is_ok_and(|id| id == PROG_ID))
}

/// Windows only lets the user change the default browser, so this opens
/// Default apps at Browzy's page.
pub fn make_default(app: &AppHandle) -> Result<(), String> {
    register().map_err(|e| e.to_string())?;
    app.opener()
        .open_url("ms-settings:defaultapps?registeredAppUser=Browzy", None::<&str>)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_program_from_a_command() {
        assert_eq!(
            program_in("\"C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe\" --single-argument %1"),
            Some(PathBuf::from("C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"))
        );
        assert_eq!(program_in("C:\\b\\b.exe -url"), Some(PathBuf::from("C:\\b\\b.exe")));
        assert_eq!(program_in("  "), None);
    }

    #[test]
    fn tells_browsers_with_the_same_program_apart() {
        let id = |p: &str| known_for(Path::new(p)).map(|k| k.id);
        assert_eq!(id("C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe"), Some("chrome"));
        assert_eq!(id("C:\\Users\\a\\AppData\\Local\\Google\\Chrome SxS\\Application\\chrome.exe"), Some("chrome-canary"));
        assert_eq!(id("C:\\Program Files\\Firefox Developer Edition\\firefox.exe"), Some("firefox-dev"));
        assert_eq!(id("C:\\Program Files\\Unknown\\thing.exe"), None);
    }

    #[test]
    fn makes_safe_ids_for_unknown_browsers() {
        assert_eq!(id_for("Pale Moon.exe"), "win-pale-moon-exe");
    }
}
