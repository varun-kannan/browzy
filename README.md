# Browzy

Browzy is a link picker. Make it your default browser, and every link you click elsewhere comes to Browzy first. It shows the browsers you have installed, with their profiles and private modes, and you choose where the link opens. Turn on "Always open here" and that site skips the picker from then on.

It runs on macOS, Windows, Linux, Android and iOS. Each platform lets Browzy do slightly different things; [docs/platforms.md](docs/platforms.md) has the details.

| Platform | Picker | Profiles | Private windows | Becomes the default browser |
|---|---|---|---|---|
| macOS | Ring at the pointer | Chromium, Firefox-family, Dia | Yes | Yes, from System Settings |
| Windows 10/11 | Ring at the pointer | Chromium, Firefox-family | Yes | Yes, from Default apps |
| Linux | Ring at the pointer | Chromium, Firefox-family | Yes | Yes, through `xdg-mime` |
| Android 7+ | Sheet in the app | No | Firefox (Mozilla apps) | Yes, from the system prompt |
| iOS 15+ | Built-in browser, then "Open in…" | No | Firefox, Brave | Only with Apple's browser entitlement |

## Using it

1. Open Browzy and press **Set as default**. Each system then asks you to confirm the choice in its own settings.
2. Click a link in any app. The picker opens next to the pointer (on a phone, as a sheet).
3. Pick a browser with the mouse, a tap, the number keys, or the arrow keys: up and down choose the browser, left and right choose the profile. Enter opens the link, Shift+Enter opens it privately, Esc closes the picker.
4. To send a site to the same place every time, turn on **Always open here** (⌘R on macOS, Ctrl+R elsewhere) before you choose. Rules cover the site and all its subdomains, and you can edit or delete them on the home screen.

The home screen also lets you reorder browsers, hide ones you never use, and start Browzy at login on desktop systems.

Settings live in one JSON file in the system's app config folder (`~/Library/Application Support/com.varun.browzy/config.json` on macOS, `%APPDATA%\com.varun.browzy\config.json` on Windows, `~/.config/com.varun.browzy/config.json` on Linux).

## Building

You need [Bun](https://bun.sh) and a stable Rust toolchain, plus whatever the target platform needs. [docs/building.md](docs/building.md) lists the per-platform setup.

```bash
bun install
```

```bash
bun run tauri dev
```

```bash
bun run tauri build
```

Mobile builds:

```bash
bun run tauri android build --apk
```

```bash
bun run tauri ios build --target aarch64-sim --debug
```

Checks that CI runs:

```bash
bun run check
```

```bash
cd src-tauri && cargo test
```

## Layout

- `src/` is the SvelteKit front end: `Home.svelte` (rules and browsers), `Picker.svelte` (the desktop ring) and `MobilePicker.svelte` (the phone sheet).
- `src-tauri/src/` is the Rust side: link checks, rules, browser discovery and launching, with one module per platform under `platform/`.
- `src-tauri/plugins/browzy-mobile/` is a small Tauri plugin with the Kotlin and Swift code for phones.
- `src-tauri/gen/` holds the generated Android Studio and Xcode projects.

[docs/architecture.md](docs/architecture.md) explains how a link travels through these parts.
