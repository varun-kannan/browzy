mod browsers;
#[cfg(target_os = "macos")]
mod dia;
mod launch;
mod link;
#[cfg(desktop)]
mod place;
mod platform;
mod rules;

use browsers::Installed;
use rules::{Config, Rule, Target};
use std::path::PathBuf;
use std::sync::Mutex;
#[cfg(any(target_os = "macos", target_os = "ios"))]
use tauri::RunEvent;
#[cfg(desktop)]
use tauri::{LogicalPosition, PhysicalPosition, PhysicalSize, WebviewWindow};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
#[cfg(desktop)]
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

fn load_config(app: &AppHandle) -> Result<(PathBuf, Config), String> {
    let path = config_path(app)?;
    let config = Config::load(&path);
    Ok((path, config))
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
///
/// Windows reports the pointer, monitors and window positions in one physical
/// pixel space. On macOS and Linux (X11) the maths runs in points instead
/// (see `place::in_points`) and the window is moved by a logical position,
/// which goes through as points. A physical one would be divided by the
/// window's current scale, which is wrong when the window last sat on a
/// display with a different scale.
#[cfg(desktop)]
fn place_at_cursor(app: &AppHandle, window: &WebviewWindow) -> bool {
    let Ok(cursor) = app.cursor_position() else {
        let _ = window.center();
        return false;
    };
    let to_area = |position: PhysicalPosition<i32>, size: PhysicalSize<u32>| {
        let (left, top) = (f64::from(position.x), f64::from(position.y));
        place::Area {
            left,
            top,
            right: left + f64::from(size.width),
            bottom: top + f64::from(size.height),
        }
    };
    let screens: Vec<place::Screen> = app
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| place::Screen {
            frame: to_area(*m.position(), *m.size()),
            work: to_area(m.work_area().position, m.work_area().size),
            scale: m.scale_factor(),
        })
        .collect();
    let in_points = !cfg!(windows);
    let (cursor, screens) = if in_points {
        // GDK may report no primary display; X11 has one global scale then.
        let primary = app
            .primary_monitor()
            .ok()
            .flatten()
            .map(|m| m.scale_factor())
            .or_else(|| screens.first().map(|s| s.scale))
            .unwrap_or(1.0);
        place::in_points((cursor.x, cursor.y), primary, screens)
    } else {
        ((cursor.x, cursor.y), screens)
    };
    let screen = place::screen_at(cursor, &screens);
    let scale = screen.map_or(1.0, |s| s.scale);
    let spot = place::picker_origin(cursor, scale, screen.map(|s| &s.work));
    let (x, y) = (spot.x.round(), spot.y.round());
    let _ = if in_points {
        window.set_position(LogicalPosition::new(x, y))
    } else {
        window.set_position(PhysicalPosition::new(x as i32, y as i32))
    };
    spot.flipped
}

/// Places the picker before telling it about the link, so it draws the
/// right way round, then shows it.
#[cfg(desktop)]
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

/// Phones have one window, so the picker opens as a sheet inside it. On iOS
/// a link with no rule opens in Browzy's own browser instead: Apple requires
/// the default browser to show the page itself.
#[cfg(mobile)]
fn show_picker(app: &AppHandle, url: String) {
    #[cfg(target_os = "ios")]
    if platform::browse(app, &url).is_ok() {
        return;
    }
    let pick = Pick { flipped: false, url };
    set_pending(app, Some(pick.clone()));
    let _ = app.emit_to("main", "pick", pick);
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
                platform::open(&b, target.profile.as_deref(), target.private, &url)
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

/// Browsers in the user's order. The picker leaves hidden ones out; Home
/// asks for all of them.
// Commands that may reach the phone plugin are async: Tauri runs sync
// commands on the main thread, and the plugin's Kotlin or Swift side needs
// that thread to answer, so a sync call there never returns.
#[tauri::command]
async fn list_browsers(app: AppHandle, all: Option<bool>) -> Result<Vec<Installed>, String> {
    let (_, config) = load_config(&app)?;
    Ok(config.arrange(browsers::discover(&home(&app)?), all.unwrap_or(false)))
}

#[tauri::command]
fn set_browser_layout(app: AppHandle, order: Vec<String>, hidden: Vec<String>) -> Result<(), String> {
    let (path, mut config) = load_config(&app)?;
    config.order = order;
    config.hidden = hidden;
    config.save(&path)
}

#[tauri::command]
async fn open_link(
    app: AppHandle,
    url: String,
    browser: String,
    profile: Option<String>,
    private: bool,
    remember: bool,
) -> Result<(), String> {
    let url = link::validate(&url)?;
    let installed = find_browser(&app, &browser)?;
    platform::open(&installed, profile.as_deref(), private, &url)?;
    if remember {
        if let Some(domain) = rules::domain_for(&url) {
            let (path, mut config) = load_config(&app)?;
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
async fn browser_icon(app: AppHandle, id: String) -> Result<tauri::ipc::Response, String> {
    let browser = find_browser(&app, &id)?;
    let cache = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("icons");
    let bytes = platform::icon_png(&browser, &cache)?;
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
fn list_rules(app: AppHandle) -> Result<Vec<Rule>, String> {
    Ok(Config::load(&config_path(&app)?).rules)
}

#[tauri::command]
fn delete_rule(app: AppHandle, domain: String) -> Result<(), String> {
    let (path, mut config) = load_config(&app)?;
    config.rules.retain(|rule| rule.domain != domain);
    config.save(&path)
}

/// Adds or replaces a rule from Home. `previous` is the domain being edited,
/// so renaming a rule drops the old one. Returns the domain as stored.
#[tauri::command]
async fn save_rule(
    app: AppHandle,
    domain: String,
    previous: Option<String>,
    target: Target,
) -> Result<String, String> {
    let domain = rules::normalize_domain(&domain)?;
    let browser = find_browser(&app, &target.browser)?;
    launch::check(&browser, target.profile.as_deref(), target.private)?;
    let (path, mut config) = load_config(&app)?;
    if let Some(old) = previous {
        config.rules.retain(|rule| rule.domain != old);
    }
    config.remember(domain.clone(), target);
    config.save(&path)?;
    Ok(domain)
}

/// Whether Browzy is the default browser; None when the system won't say.
#[tauri::command]
async fn default_status(app: AppHandle) -> Option<bool> {
    platform::is_default(&app)
}

#[tauri::command]
async fn make_default(app: AppHandle) -> Result<(), String> {
    platform::make_default(&app)
}

/// iOS: opens a typed address in Browzy's own browser.
#[tauri::command]
async fn browse(app: AppHandle, url: String) -> Result<(), String> {
    #[cfg(target_os = "ios")]
    return platform::browse(&app, &url);
    #[cfg(not(target_os = "ios"))]
    {
        let _ = (app, url);
        Err("only iOS has a built-in browser".into())
    }
}

#[cfg(desktop)]
mod desktop {
    //! The tray menu and starting at login.

    use super::show_home;
    use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
    use tauri::tray::TrayIconBuilder;
    use tauri::{App, AppHandle, Manager, Wry};
    use tauri_plugin_autostart::ManagerExt;

    /// Passed when started at login, so Browzy waits quietly for links.
    pub const HIDDEN_ARG: &str = "--hidden";

    /// The tray's "Start at login" item, kept in step with Home's switch.
    pub struct LoginItem(pub CheckMenuItem<Wry>);

    pub fn login_enabled(app: &AppHandle) -> bool {
        app.autolaunch().is_enabled().unwrap_or(false)
    }

    pub fn set_login(app: &AppHandle, enabled: bool) -> Result<(), String> {
        let launcher = app.autolaunch();
        let result = if enabled { launcher.enable() } else { launcher.disable() };
        result.map_err(|e| e.to_string())?;
        if let Some(item) = app.try_state::<LoginItem>() {
            let _ = item.0.set_checked(enabled);
        }
        Ok(())
    }

    pub fn tray(app: &App) -> tauri::Result<()> {
        let open = MenuItem::with_id(app, "open", "Open Browzy", true, None::<&str>)?;
        let login = CheckMenuItem::with_id(
            app,
            "login",
            "Start at login",
            true,
            login_enabled(app.handle()),
            None::<&str>,
        )?;
        let quit = MenuItem::with_id(app, "quit", "Quit Browzy", true, None::<&str>)?;
        let menu = Menu::with_items(app, &[&open, &login, &PredefinedMenuItem::separator(app)?, &quit])?;
        let mut builder = TrayIconBuilder::with_id("browzy")
            .tooltip("Browzy")
            .menu(&menu)
            .show_menu_on_left_click(true)
            .on_menu_event(|app, event| match event.id.as_ref() {
                "open" => show_home(app),
                "login" => {
                    // The item has already toggled itself.
                    let wanted = app
                        .try_state::<LoginItem>()
                        .and_then(|item| item.0.is_checked().ok())
                        .unwrap_or(false);
                    let _ = set_login(app, wanted);
                    use tauri::Emitter;
                    let _ = app.emit_to("main", "login-changed", wanted);
                }
                "quit" => app.exit(0),
                _ => {}
            });
        // The macOS menu bar wants a one-colour template it can tint for a
        // light or dark bar; other trays show the full-colour app icon.
        #[cfg(target_os = "macos")]
        {
            builder = builder.icon_templated(tauri::include_image!("icons/tray.png"));
        }
        #[cfg(not(target_os = "macos"))]
        if let Some(icon) = app.default_window_icon() {
            builder = builder.icon(icon.clone());
        }
        builder.build(app)?;
        app.manage(LoginItem(login));
        Ok(())
    }
}

#[tauri::command]
fn get_login_item(app: AppHandle) -> bool {
    #[cfg(desktop)]
    return desktop::login_enabled(&app);
    #[cfg(mobile)]
    {
        let _ = app;
        false
    }
}

#[tauri::command]
fn set_login_item(app: AppHandle, enabled: bool) -> Result<(), String> {
    #[cfg(desktop)]
    return desktop::set_login(&app, enabled);
    #[cfg(mobile)]
    {
        let _ = (app, enabled);
        Err("not supported on this system".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();
    // Must come first: a second copy started for a link hands it over here
    // and exits. On Linux the deep-link feature turns that link into an
    // open-url event; Windows handles it in the callback.
    #[cfg(any(windows, target_os = "linux"))]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let links = link::in_args(argv.into_iter());
            if links.is_empty() {
                show_home(app);
            }
            // tauri.windows.conf.json lists no deep-link schemes, so nothing else picks these up.
            #[cfg(windows)]
            for url in links {
                handle_link(app, &url);
            }
        }));
    }
    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_deep_link::init()).plugin(
            tauri_plugin_autostart::Builder::new()
                .args([desktop::HIDDEN_ARG])
                .build(),
        );
    }
    #[cfg(mobile)]
    {
        builder = builder.plugin(tauri_plugin_browzy_mobile::init());
    }
    builder
        .plugin(tauri_plugin_opener::init())
        .manage(Pending::default())
        .invoke_handler(tauri::generate_handler![
            get_pending,
            list_browsers,
            set_browser_layout,
            open_link,
            dismiss,
            list_rules,
            delete_rule,
            save_rule,
            browser_icon,
            default_status,
            make_default,
            browse,
            get_login_item,
            set_login_item
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            platform::setup(&handle);
            #[cfg(desktop)]
            desktop::tray(app)?;
            #[cfg(desktop)]
            {
                let quiet = std::env::args().any(|arg| arg == desktop::HIDDEN_ARG);
                #[cfg_attr(not(windows), allow(unused_mut))]
                let mut urls: Vec<String> =
                    app.deep_link().get_current()?.unwrap_or_default().into_iter().map(String::from).collect();
                #[cfg(windows)]
                urls.extend(link::in_args(std::env::args()));
                if urls.is_empty() && !quiet {
                    show_home(&handle);
                }
                for url in urls {
                    handle_link(&handle, &url);
                }
                let listener = handle.clone();
                app.deep_link().on_open_url(move |event| {
                    for url in event.urls() {
                        handle_link(&listener, url.as_str());
                    }
                });
            }
            // The shared config starts the main window hidden for desktop's
            // quiet start; a phone always shows it.
            #[cfg(mobile)]
            show_home(&handle);
            // iOS links arrive as RunEvent::Opened, handled in run() below.
            // Registered off the main thread for the same reason as the async
            // commands. Links that arrive first wait in the Kotlin plugin.
            #[cfg(target_os = "android")]
            {
                use tauri_plugin_browzy_mobile::MobileExt;
                let listener = handle.clone();
                tauri::async_runtime::spawn(async move {
                    let app = listener.clone();
                    let registered = listener.browzy_mobile().on_link(move |url| {
                        let app = app.clone();
                        tauri::async_runtime::spawn(async move { handle_link(&app, &url) });
                    });
                    if let Err(e) = registered {
                        eprintln!("browzy: could not receive links: {e}");
                    }
                });
            }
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
        .run(|_app, _event| {
            // Clicking the Dock icon brings back the home window.
            #[cfg(target_os = "macos")]
            if let RunEvent::Reopen { .. } = _event {
                show_home(_app);
            }
            // Off the main thread: handling a link may call the Swift plugin,
            // which needs the main thread itself.
            #[cfg(target_os = "ios")]
            if let RunEvent::Opened { urls } = &_event {
                for url in urls.clone() {
                    let app = _app.clone();
                    tauri::async_runtime::spawn(async move { handle_link(&app, url.as_str()) });
                }
            }
        });
}
