# How a link travels

Browzy is a Tauri 2 app. The window contents are a SvelteKit page (`src/`), and everything that touches the system is Rust (`src-tauri/src/`).

## Arrival

The operating system hands Browzy a link because Browzy is registered as the default browser.

- On macOS and Linux the deep-link plugin delivers it, either at launch or to the running copy. On Windows Browzy reads it from the command line itself (see [platforms.md](platforms.md#windows)). On Windows and Linux the single-instance plugin forwards links from a second copy to the first.
- On Android the link comes in as a `VIEW` intent. The Kotlin plugin queues it until the Rust side has registered its handler, then passes it through a Tauri channel.
- On iOS it arrives as `RunEvent::Opened`.

Every path ends in `handle_link` in `lib.rs`.

## Checking and rules

`link::validate` refuses anything that is not an http or https link with a host, apart from local HTML files that the system opens with the default browser. The link then goes to the rules in `config.json` (`rules.rs`). A rule matches its domain and every subdomain. If a rule matches and its browser is installed, the link opens there at once.

## The picker

With no matching rule, Browzy shows the picker.

- Desktop: a separate transparent window (`Picker.svelte`) placed at the pointer by `place.rs`, mirrored when the pointer is near the right edge of the screen.
- Android: a sheet (`MobilePicker.svelte`) inside the main window, sent the link as a `pick` event.
- iOS: Browzy's own browser (`BrowserViewController.swift`), with "Open in…" for other browsers.

The link also sits in a `Pending` slot, so a window that loads late can still ask for it with `get_pending`.

## Opening

The picker calls `open_link` with the browser, profile and private flag. Rust looks the browser up again rather than trusting the page, checks the link once more, saves a rule if "Always open here" was on, and calls `platform::open`. Desktop platforms start the browser program directly with an argument list and never through a shell. Phones go through the `browzy-mobile` plugin.

## Threads on phones

Tauri runs synchronous commands on the main thread, and the Kotlin and Swift plugin code needs that same thread to reply. Any command that can reach the plugin is therefore `async`, and link handling on phones runs on the async runtime. A synchronous command that waits on the plugin freezes the app.

## Files

| Path | What it holds |
|---|---|
| `src-tauri/src/lib.rs` | Commands, window handling, startup |
| `src-tauri/src/link.rs` | Link validation |
| `src-tauri/src/rules.rs` | Rules, browser order and hidden browsers in `config.json` |
| `src-tauri/src/browsers.rs` | Browser catalog types and profile readers |
| `src-tauri/src/launch.rs` | Building the command line for each browser engine |
| `src-tauri/src/platform/` | One module per platform: discovery, opening, icons, default browser |
| `src-tauri/plugins/browzy-mobile/` | Kotlin and Swift code for Android and iOS |
| `src/lib/Home.svelte` | Rules, browsers and setup screen |
| `src/lib/Picker.svelte` | Desktop picker ring |
| `src/lib/MobilePicker.svelte` | Phone picker sheet |
