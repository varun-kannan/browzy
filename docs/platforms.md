# Platform notes

Browzy shares one front end and one Rust core across every platform. What changes per platform is how it finds browsers, how it starts them, and how it asks to become the default browser. Each of those lives in `src-tauri/src/platform/`.

## macOS

Browsers are found as `.app` bundles in `/Applications` and `~/Applications`. Browzy knows the Chrome, Edge, Brave, Vivaldi, Opera, Arc, Firefox, Zen, LibreWolf, Safari and Dia families, among others; the full list is in `platform/macos.rs`. Links open through `/usr/bin/open` with the browser's own profile and private-window flags.

Profiles are read from each browser's data folder: `Local State` for Chromium browsers and `profiles.ini` for Firefox-family ones. Dia's profiles come through AppleScript.

**Set as default** opens Desktop & Dock in System Settings. Pick Browzy under "Default web browser". Browzy declares the http and https URL schemes and HTML documents in its `Info.plist`, which is what makes it appear in that list.

## Windows

Browsers are the ones registered under `StartMenuInternet` in the registry. Icons are pulled from each program with a PowerShell script; the paths go to that script as arguments, never as code.

**Set as default** registers Browzy as a browser (capabilities and URL associations) and opens Settings > Default apps, where you pick Browzy for HTTP and HTTPS. Windows does not let apps set this themselves.

Only one copy of Browzy runs. When Windows starts a second copy for a link, the single-instance plugin hands the link to the first copy and the second exits. Browzy reads links from its own command line on Windows, so `tauri.windows.conf.json` lists no deep-link schemes. With schemes listed, Tauri's MSI and NSIS installers would overwrite the system-wide `http` and `https` classes, and uninstalling would delete them. Browzy registers itself for the current user each time it starts instead, and Windows routes links to it only after you pick it in Default apps.

## Linux

Browsers are found through their `.desktop` entries in the XDG data folders, including Flatpak and Snap exports. The entry's `Exec` line is split into words and run directly, with no shell.

**Set as default** writes a desktop entry for Browzy and makes it the `xdg-mime` default for `x-scheme-handler/http` and `https`. Start at login uses an autostart entry.

Linux builds need WebKitGTK 4.1 and the AppIndicator library for the tray icon; see [building.md](building.md).

## Android

The Kotlin half of the `browzy-mobile` plugin lists every app that can open an https link, minus Browzy itself, with each one's name and icon. A link is handed over with an `ACTION_VIEW` intent aimed at the chosen package, so it never comes back to Browzy. Mozilla apps (package names starting `org.mozilla.`) also get a private-tab option.

Browzy's main activity accepts `VIEW` intents for http and https with no host filter, which is what Android looks for when it lists browser apps. **Set as default** asks for the browser role through `RoleManager` on Android 10 and later, and opens the default-apps settings on older versions.

Phones have no browser profiles, so the picker sheet shows browsers and a private button only. Rules and "Always open here" work as on desktop.

## iOS

Apple only lets an app be the default browser if it is a real browser, so Browzy on iOS includes one: a `WKWebView` with an address bar, back and forward, reload, and an **Open in…** menu that sends the page to another installed browser. A link with no rule opens there. A link that has a rule goes straight to that browser.

Installed browsers are found by probing their URL schemes with `canOpenURL` (Chrome, Firefox, Brave and Edge). Those schemes are listed under `LSApplicationQueriesSchemes` in `src-tauri/gen/apple/browzy_iOS/Info.plist`. Firefox and Brave accept a private-tab flag.

To ship Browzy as a default browser you need Apple's approval:

1. Request the default browser entitlement from Apple for your developer account.
2. Once granted, add `com.apple.developer.web-browser` with the value `true` to `src-tauri/gen/apple/browzy_iOS/browzy_iOS.entitlements`.
3. Sign with a provisioning profile that includes the entitlement.

The entitlement is left out of the repository because a device build signed without it fails. Without it, Browzy still works as a picker and browser you open yourself, and **Set as default** opens its page in Settings. iOS 18.2 and later report whether Browzy is the default; older versions do not say.
