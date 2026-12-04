//! Android and iOS: the Kotlin and Swift code in the browzy-mobile plugin
//! finds browsers and opens links in them. Android can become the default
//! browser; iOS shows links in Browzy's own browser first, as Apple requires.

use crate::browsers::{Engine, Installed};
use base64::Engine as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use tauri::AppHandle;
use tauri_plugin_browzy_mobile::MobileExt;
use url::Url;

// Browser discovery has no app handle of its own, so setup keeps one.
static APP: OnceLock<AppHandle> = OnceLock::new();

fn app() -> Result<&'static AppHandle, String> {
    APP.get().ok_or_else(|| "Browzy is still starting".to_string())
}

pub fn setup(app: &AppHandle) {
    let _ = APP.set(app.clone());
}

pub fn discover(_home: &Path) -> Vec<Installed> {
    let Ok(app) = app() else {
        return Vec::new();
    };
    app.browzy_mobile()
        .list_browsers()
        .unwrap_or_default()
        .into_iter()
        .map(|b| {
            // "private" stands in for a flag: mobile browsers take a private
            // request through the plugin instead.
            let private = b.supports_private.then_some("private");
            let mut browser = Installed::new(&b.id, &b.name, Engine::Plain, private, PathBuf::new(), Vec::new());
            browser.icon = b.icon;
            browser
        })
        .collect()
}

pub fn open(browser: &Installed, profile: Option<&str>, private: bool, url: &Url) -> Result<(), String> {
    crate::launch::check(browser, profile, private)?;
    app()?.browzy_mobile().open(url.as_str(), &browser.id, private)
}

pub fn icon_png(browser: &Installed, _cache_dir: &Path) -> Result<Vec<u8>, String> {
    let icon = browser.icon.as_deref().ok_or_else(|| format!("no icon for {}", browser.id))?;
    base64::engine::general_purpose::STANDARD
        .decode(icon)
        .map_err(|e| e.to_string())
}

pub fn is_default(app: &AppHandle) -> Option<bool> {
    app.browzy_mobile().is_default()
}

pub fn make_default(app: &AppHandle) -> Result<(), String> {
    app.browzy_mobile().request_default()
}

/// iOS: shows a page in Browzy's own browser.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub fn browse(app: &AppHandle, url: &str) -> Result<(), String> {
    app.browzy_mobile().browse(url)
}
