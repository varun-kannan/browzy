mod browsers;
mod dia;
mod icons;
mod launch;
mod link;
mod place;
mod rules;

use browsers::Installed;
use rules::{Config, Rule, Target};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, RunEvent, State, WebviewWindow, WindowEvent};
use tauri_plugin_deep_link::DeepLinkExt;

/// A link waiting for a choice, and whether the picker opened mirrored.
#[derive(Clone, serde::Serialize)]
struct Pick {
    url: String,
    flipped: bool,
}

/// The link waiting for a choice. The window may not be loaded yet when a
/// link arrives at startup, so it asks for this once it is ready.
#[derive(Default)]
struct Pending(Mutex<Option<Pick>>);

fn set_pending(app: &AppHandle, value: Option<Pick>) {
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

fn show_home(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Moves the picker to the pointer and says whether it opens mirrored.
fn place_at_cursor(app: &AppHandle, window: &WebviewWindow) -> bool {
    let Ok(cursor) = app.cursor_position() else {
        let _ = window.center();
        return false;
    };
    let monitor = app.monitor_from_point(cursor.x, cursor.y).ok().flatten();
    let scale = monitor.as_ref().map_or(1.0, |m| m.scale_factor());
    let area = monitor.as_ref().map(|m| {
        let work = m.work_area();
        let (left, top) = (f64::from(work.position.x), f64::from(work.position.y));
        place::Area {
            left,
            top,
            right: left + f64::from(work.size.width),
            bottom: top + f64::from(work.size.height),
        }
    });
    let spot = place::picker_origin((cursor.x, cursor.y), scale, area.as_ref());
    let _ = window.set_position(PhysicalPosition::new(spot.x.round() as i32, spot.y.round() as i32));
    spot.flipped
}

/// Places the picker before telling it about the link, so it draws the
/// right way round, then shows it.
fn show_picker(app: &AppHandle, url: String) {
    let Some(window) = app.get_webview_window("picker") else {
        return;
    };
    let pick = Pick { flipped: place_at_cursor(app, &window), url };
    set_pending(app, Some(pick.clone()));
    let _ = app.emit_to("picker", "pick", pick);
    let _ = window.show();
    let _ = window.set_focus();
}

fn hide_picker(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("picker") {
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
    show_picker(app, url.to_string());
}

#[tauri::command]
fn get_pending(state: State<Pending>) -> Option<Pick> {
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
            let _ = app.emit_to("main", "rules-changed", ());
        }
    }
    set_pending(&app, None);
    hide_picker(&app);
    Ok(())
}

#[tauri::command]
fn dismiss(app: AppHandle) {
    set_pending(&app, None);
    hide_picker(&app);
}

/// The browser's own app icon as PNG bytes; the front end falls back to
/// initials when this fails.
#[tauri::command]
fn browser_icon(app: AppHandle, id: String) -> Result<tauri::ipc::Response, String> {
    let browser = find_browser(&app, &id)?;
    let cache = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("icons");
    let bytes = icons::png(&browser.app_path, &browser.id, &cache)?;
    Ok(tauri::ipc::Response::new(bytes))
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
            delete_rule,
            browser_icon
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            match app.deep_link().get_current()? {
                Some(urls) if !urls.is_empty() => {
                    for url in urls {
                        handle_link(&handle, url.as_str());
                    }
                }
                _ => show_home(&handle),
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
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            // Clicking the Dock icon brings back the home window.
            if let RunEvent::Reopen { .. } = event {
                show_home(app);
            }
        });
}
