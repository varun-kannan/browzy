mod browsers;
mod dia;
mod launch;
mod link;
mod rules;

use browsers::Installed;
use rules::{Config, Rule, Target};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_deep_link::DeepLinkExt;

/// The link waiting for a choice. The window may not be loaded yet when a
/// link arrives at startup, so it asks for this once it is ready.
#[derive(Default)]
struct Pending(Mutex<Option<String>>);

fn set_pending(app: &AppHandle, value: Option<String>) {
    if let Ok(mut pending) = app.state::<Pending>().0.lock() {
        *pending = value;
    }
}

fn home(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().home_dir().map_err(|e| e.to_string())
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    Ok(dir.join("config.json"))
}

fn find_browser(app: &AppHandle, id: &str) -> Result<Installed, String> {
    browsers::discover(&home(app)?)
        .into_iter()
        .find(|b| b.id == id)
        .ok_or_else(|| format!("browser \"{id}\" is not installed"))
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn hide_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

fn handle_link(app: &AppHandle, raw: &str) {
    let Ok(url) = link::validate(raw) else {
        return;
    };
    if let Ok(path) = config_path(app) {
        if let Some(target) = Config::load(&path).find(&url).cloned() {
            let opened = find_browser(app, &target.browser).and_then(|b| {
                launch::open(&b, target.profile.as_deref(), target.private, &url)
            });
            if opened.is_ok() {
                return;
            }
        }
    }
    set_pending(app, Some(url.to_string()));
    let _ = app.emit("pick", url.as_str());
    show_window(app);
}

#[tauri::command]
fn get_pending(state: State<Pending>) -> Option<String> {
    state.0.lock().ok().and_then(|pending| pending.clone())
}

#[tauri::command]
fn list_browsers(app: AppHandle) -> Result<Vec<Installed>, String> {
    Ok(browsers::discover(&home(&app)?))
}

#[tauri::command]
fn open_link(
    app: AppHandle,
    url: String,
    browser: String,
    profile: Option<String>,
    private: bool,
    remember: bool,
) -> Result<(), String> {
    let url = link::validate(&url)?;
    let installed = find_browser(&app, &browser)?;
    launch::open(&installed, profile.as_deref(), private, &url)?;
    if remember {
        if let Some(domain) = rules::domain_for(&url) {
            let path = config_path(&app)?;
            let mut config = Config::load(&path);
            config.remember(
                domain,
                Target {
                    browser,
                    profile,
                    private,
                },
            );
            config.save(&path)?;
        }
    }
    set_pending(&app, None);
    hide_window(&app);
    Ok(())
}

#[tauri::command]
fn dismiss(app: AppHandle) {
    set_pending(&app, None);
    hide_window(&app);
}

#[tauri::command]
fn list_rules(app: AppHandle) -> Result<Vec<Rule>, String> {
    Ok(Config::load(&config_path(&app)?).rules)
}

#[tauri::command]
fn delete_rule(app: AppHandle, domain: String) -> Result<(), String> {
    let path = config_path(&app)?;
    let mut config = Config::load(&path);
    config.rules.retain(|rule| rule.domain != domain);
    config.save(&path)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_deep_link::init())
        .manage(Pending::default())
        .invoke_handler(tauri::generate_handler![
            get_pending,
            list_browsers,
            open_link,
            dismiss,
            list_rules,
            delete_rule
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            match app.deep_link().get_current()? {
                Some(urls) if !urls.is_empty() => {
                    for url in urls {
                        handle_link(&handle, url.as_str());
                    }
                }
                _ => show_window(&handle),
            }
            let listener = handle.clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    handle_link(&listener, url.as_str());
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window hides it; the app must stay running to
            // receive the next link.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
