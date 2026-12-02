use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Chromium,
    Gecko,
    /// Dia: profiles through AppleScript, links handed over normally.
    Dia,
    Plain,
}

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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Profile {
    /// What the browser's command line expects: a folder name for Chromium,
    /// a profile name for Gecko.
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Installed {
    pub id: String,
    pub name: String,
    #[serde(skip)]
    pub app_path: PathBuf,
    pub engine: Engine,
    #[serde(skip)]
    pub private_flag: Option<String>,
    pub supports_private: bool,
    pub profiles: Vec<Profile>,
}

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
            Some(Installed {
                id: known.id.to_string(),
                name: known.name.to_string(),
                app_path,
                engine: known.engine,
                private_flag: known.private_flag.map(str::to_string),
                // Dia's private window comes from its menu, not a flag.
                supports_private: known.private_flag.is_some() || known.engine == Engine::Dia,
                profiles,
            })
        })
        .collect()
}

fn read_profiles(engine: Engine, dir: &Path) -> Vec<Profile> {
    let read = |file: &str| std::fs::read_to_string(dir.join(file)).ok();
    match engine {
        Engine::Chromium => read("Local State")
            .map(|text| chromium_profiles(&text))
            .unwrap_or_default(),
        Engine::Gecko => read("profiles.ini")
            .map(|text| gecko_profiles(&text))
            .unwrap_or_default(),
        Engine::Dia | Engine::Plain => Vec::new(),
    }
}

pub fn chromium_profiles(local_state: &str) -> Vec<Profile> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(local_state) else {
        return Vec::new();
    };
    let Some(cache) = value
        .pointer("/profile/info_cache")
        .and_then(|v| v.as_object())
    else {
        return Vec::new();
    };
    let mut profiles: Vec<Profile> = cache
        .iter()
        .map(|(dir, info)| {
            let name = info
                .get("name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(dir);
            Profile {
                id: dir.clone(),
                name: name.to_string(),
            }
        })
        .collect();
    // "Default" first, then "Profile 1", "Profile 2", ... in number order.
    profiles.sort_by_key(|p| {
        let number = p
            .id
            .strip_prefix("Profile ")
            .and_then(|n| n.parse::<u32>().ok());
        (p.id != "Default", number.unwrap_or(u32::MAX), p.id.clone())
    });
    profiles
}

pub fn gecko_profiles(ini: &str) -> Vec<Profile> {
    let mut profiles = Vec::new();
    let mut in_profile = false;
    for line in ini.lines().map(str::trim) {
        if line.starts_with('[') {
            in_profile = line.starts_with("[Profile");
        } else if in_profile {
            if let Some(name) = line.strip_prefix("Name=").filter(|n| !n.is_empty()) {
                profiles.push(Profile {
                    id: name.to_string(),
                    name: name.to_string(),
                });
            }
        }
    }
    profiles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_chromium_profile_names_in_folder_order() {
        let json = r#"{"profile":{"info_cache":{
            "Profile 10":{"name":"Ten"},
            "Profile 2":{"name":"Work"},
            "Default":{"name":"Personal"}
        }}}"#;
        let names: Vec<_> = chromium_profiles(json)
            .into_iter()
            .map(|p| (p.id, p.name))
            .collect();
        assert_eq!(
            names,
            [
                ("Default".into(), "Personal".into()),
                ("Profile 2".into(), "Work".into()),
                ("Profile 10".into(), "Ten".into()),
            ]
        );
    }

    #[test]
    fn falls_back_to_folder_name_when_chromium_profile_has_no_name() {
        let json = r#"{"profile":{"info_cache":{"Profile 3":{"name":""}}}}"#;
        assert_eq!(chromium_profiles(json)[0].name, "Profile 3");
    }

    #[test]
    fn returns_no_chromium_profiles_for_broken_or_unexpected_files() {
        assert!(chromium_profiles("not json").is_empty());
        assert!(chromium_profiles(r#"{"profile":{}}"#).is_empty());
        assert!(chromium_profiles(r#"{"profile":{"info_cache":[]}}"#).is_empty());
    }

    #[test]
    fn reads_gecko_profiles_and_skips_install_sections() {
        let ini = "[Install4F96D1932A9F858E]\nDefault=Profiles/abc.default-release\n\n\
                   [Profile1]\nName=work\nIsRelative=1\nPath=Profiles/x.work\n\n\
                   [Profile0]\nName=default-release\nIsRelative=1\n\n[General]\nVersion=2\n";
        let names: Vec<_> = gecko_profiles(ini).into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["work", "default-release"]);
    }

    #[test]
    fn returns_no_gecko_profiles_for_empty_file() {
        assert!(gecko_profiles("").is_empty());
    }
}
