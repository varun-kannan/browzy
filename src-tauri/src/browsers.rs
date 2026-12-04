// Phones list browsers through the mobile plugin, so the profile readers and
// desktop engines go unused there.
#![cfg_attr(mobile, allow(dead_code))]

use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Chromium,
    Gecko,
    /// Dia (macOS only): profiles through AppleScript, links handed over normally.
    Dia,
    Plain,
}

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
    /// The .app bundle on macOS, the program to run on Windows and Linux.
    #[serde(skip)]
    pub app_path: PathBuf,
    /// Linux only: arguments from the desktop entry that come before ours,
    /// such as `run org.mozilla.firefox` for a Flatpak.
    #[serde(skip)]
    pub command: Vec<String>,
    /// Linux: the desktop entry's icon name or path. Android: the icon as
    /// base64 PNG.
    #[serde(skip)]
    #[cfg_attr(not(any(target_os = "linux", target_os = "android")), allow(dead_code))]
    pub icon: Option<String>,
    pub engine: Engine,
    #[serde(skip)]
    pub private_flag: Option<String>,
    pub supports_private: bool,
    pub profiles: Vec<Profile>,
    /// Hidden from the picker by the user; Home still lists it.
    pub hidden: bool,
}

/// Every supported browser found on this computer, in catalog order.
pub fn discover(home: &Path) -> Vec<Installed> {
    crate::platform::discover(home)
}

impl Installed {
    pub fn new(
        id: &str,
        name: &str,
        engine: Engine,
        private_flag: Option<&str>,
        app_path: PathBuf,
        profiles: Vec<Profile>,
    ) -> Installed {
        Installed {
            id: id.to_string(),
            name: name.to_string(),
            app_path,
            command: Vec::new(),
            icon: None,
            engine,
            private_flag: private_flag.map(str::to_string),
            // Dia's private window comes from its menu, not a flag.
            supports_private: private_flag.is_some() || engine == Engine::Dia,
            profiles,
            hidden: false,
        }
    }
}

/// Profiles from a Chromium `Local State` or Gecko `profiles.ini` folder.
pub fn read_profiles(engine: Engine, dir: &Path) -> Vec<Profile> {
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
