//! Android and iOS: the desktop way of finding and starting browsers does not
//! exist there, so these report nothing until a mobile plugin is written.

use crate::browsers::Installed;
use std::path::Path;
use tauri::AppHandle;
use url::Url;

pub fn discover(_home: &Path) -> Vec<Installed> {
    Vec::new()
}

pub fn open(browser: &Installed, _profile: Option<&str>, _private: bool, _url: &Url) -> Result<(), String> {
    Err(format!("opening {} is not supported on this system yet", browser.name))
}

pub fn icon_png(browser: &Installed, _cache_dir: &Path) -> Result<Vec<u8>, String> {
    Err(format!("no icon for {}", browser.id))
}

pub fn setup(_app: &AppHandle) {}

pub fn is_default(_app: &AppHandle) -> Option<bool> {
    None
}

pub fn make_default(_app: &AppHandle) -> Result<(), String> {
    Err("not supported on this system yet".into())
}
