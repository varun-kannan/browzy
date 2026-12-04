//! Browzy's mobile half. The app depends on this only when building for
//! Android or iOS; the Kotlin and Swift code does the work.

use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{Manager, Runtime};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_browzy);

/// A browser installed on the phone.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MobileBrowser {
    /// Android package name, or Browzy's own id on iOS.
    pub id: String,
    pub name: String,
    pub supports_private: bool,
    /// The app icon as base64 PNG. iOS does not share other apps' icons.
    pub icon: Option<String>,
}

pub struct Mobile<R: Runtime>(PluginHandle<R>);

#[derive(Deserialize)]
struct Browsers {
    browsers: Vec<MobileBrowser>,
}

#[derive(Deserialize)]
struct Flag {
    value: Option<bool>,
}

impl<R: Runtime> Mobile<R> {
    pub fn list_browsers(&self) -> Result<Vec<MobileBrowser>, String> {
        self.0
            .run_mobile_plugin::<Browsers>("listBrowsers", ())
            .map(|b| b.browsers)
            .map_err(|e| e.to_string())
    }

    pub fn open(&self, url: &str, id: &str, private: bool) -> Result<(), String> {
        self.0
            .run_mobile_plugin::<serde_json::Value>("open", json!({ "url": url, "id": id, "privateWindow": private }))
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// None when the system won't say.
    pub fn is_default(&self) -> Option<bool> {
        self.0.run_mobile_plugin::<Flag>("isDefault", ()).ok().and_then(|f| f.value)
    }

    /// Shows the system's default browser chooser or settings page.
    pub fn request_default(&self) -> Result<(), String> {
        self.0
            .run_mobile_plugin::<serde_json::Value>("requestDefault", ())
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Android: calls `f` with each web link Android sends to Browzy,
    /// including the one it was started with.
    #[cfg(target_os = "android")]
    pub fn on_link(&self, f: impl Fn(String) + Send + Sync + 'static) -> Result<(), String> {
        use tauri::ipc::{Channel, InvokeResponseBody};

        #[derive(Deserialize)]
        struct Link {
            url: String,
        }

        let handler: Channel<serde_json::Value> = Channel::new(move |body| {
            if let InvokeResponseBody::Json(json) = body {
                if let Ok(link) = serde_json::from_str::<Link>(&json) {
                    f(link.url);
                }
            }
            Ok(())
        });
        self.0
            .run_mobile_plugin::<serde_json::Value>("setLinkHandler", json!({ "handler": handler }))
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// iOS: shows the page in Browzy's own browser.
    pub fn browse(&self, url: &str) -> Result<(), String> {
        self.0
            .run_mobile_plugin::<serde_json::Value>("browse", json!({ "url": url }))
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

pub trait MobileExt<R: Runtime> {
    fn browzy_mobile(&self) -> &Mobile<R>;
}

impl<R: Runtime, T: Manager<R>> MobileExt<R> for T {
    fn browzy_mobile(&self) -> &Mobile<R> {
        self.state::<Mobile<R>>().inner()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("browzy-mobile")
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            let handle = api.register_android_plugin("com.varun.browzy.mobile", "BrowzyPlugin")?;
            #[cfg(target_os = "ios")]
            let handle = api.register_ios_plugin(init_plugin_browzy)?;
            app.manage(Mobile(handle));
            Ok(())
        })
        .build()
}
