# What Browzy is and what it does

Browzy is a link picker. You make it your default browser, but it doesn't browse the web itself (except on iOS, covered below). When you click a link in another app, the link goes to Browzy first. Browzy shows the browsers installed on your device and you choose which one opens the link: a work Chrome profile, a private Firefox window, Safari, and so on. You can also tell Browzy to always send a site to the same place, and from then on links to that site skip the picker.

It runs on macOS, Windows, Linux, Android and iOS from one code base: a SvelteKit front end inside a Tauri 2 shell, with the system work done in Rust.

## The problem it solves

Plenty of people keep more than one browser, or one browser with several profiles. Work accounts live in one, personal accounts in another, a third is for testing or for sites you'd rather keep away from your main history. The operating system only lets one of them be the default, so every link from mail, chat, a terminal or a document opens in that one. Then you copy the address, switch browsers and paste it again.

Browzy sits in the default slot and asks where each link should go. Once you've answered for a site, it stops asking.

## A link from click to browser

1. **The system hands Browzy the link.** As the default browser, Browzy receives every web link clicked outside a browser, and also local HTML files that you double-click.
2. **Browzy checks it.** Only `http` and `https` links that have a host are accepted, plus local `.html`, `.htm` and `.xhtml` files on this machine. Anything else (`javascript:`, `data:`, `ftp:`, files on network shares, or text that looks like a command-line flag such as `--incognito`) is dropped before it can reach a browser.
3. **Browzy looks for a rule.** If you've saved a rule for the link's site and that browser is still installed, the link opens there straight away and you see nothing.
4. **Otherwise the picker opens.** You choose a browser, and optionally a profile or a private window.
5. **The browser opens the link.** Browzy looks the browser up again on its own side instead of trusting what the window sent, checks the link a second time, and starts the browser. On desktop systems it runs the browser program directly with a list of arguments, never through a shell.

## The picker

### On a computer

The picker is a small, transparent window that appears at the mouse pointer. The link sits in the middle on a sphere, with your browsers fanned out on a ring beside it. If the pointer is near the right edge of the screen, the ring mirrors and opens to the left so it stays on screen.

The card shows the site's domain in large type with the rest of the address beneath it, so you can see where a link goes before you open it. A local file shows as "Local page".

You can choose with the mouse or the keyboard:

| Key | Action |
|---|---|
| 1 to 9 | Select a browser by its position |
| Up / Down | Move between browsers |
| Left / Right | Move between the selected browser's profiles |
| Enter | Open the link |
| Shift+Enter | Open it in a private window |
| Cmd+R (macOS) or Ctrl+R | Toggle "Always open here" |
| Cmd+C or Ctrl+C | Copy the link |
| Esc | Close the picker without opening anything |

Clicking anywhere outside the picker closes it, like a menu. There's also a copy button for when you only want the address.

### On Android

Phones have no pointer and no browser profiles, so the picker is a sheet that slides up over the Browzy window. Each installed browser gets a large row. Mozilla browsers also get a **Private** button. The "Always open here" switch and a **Cancel** button sit underneath.

### On iOS

Apple only lets a real browser become the default, so Browzy on iOS includes a simple one: a web view with an address bar, back and forward, reload, and an **Open in...** menu. A link with no rule opens in Browzy's own browser, and you can pass it on to Chrome, Firefox, Brave or Edge from there. A link that has a rule goes straight to that browser. The home screen also has an address field, so you can use Browzy's browser directly.

## Rules

A rule says "links to this site open in this browser", with an optional profile and private mode.

- **Making one from the picker.** Turn on "Always open here" before you choose a browser, and Browzy saves a rule for that link's site with the browser, profile and private setting you picked. Local files can't have rules.
- **Making one by hand.** On the home screen, **+ Add rule** takes a domain and a target. You can type a bare domain (`github.com`) or paste a whole link, and Browzy keeps only the host, lower-cased and without a leading `www.`. A domain needs a dot in it, apart from `localhost`.
- **What a rule covers.** A rule matches its domain and every subdomain, so `github.com` also covers `gist.github.com`. A domain that only ends in the same letters doesn't count: `notgithub.com` is a different site.
- **Changing them.** Each rule on the home screen has edit and remove buttons. Saving a rule for a domain that already has one replaces it. If more than one rule could match a link, the first one in the list wins.
- **When the browser is gone.** If a rule points at a browser that has been uninstalled, Browzy shows the picker instead of failing silently.

## The home screen

The home window opens when you launch Browzy yourself. It has two parts.

The sidebar shows whether Browzy is currently your default browser. If it isn't, there's a **Set as default** button with a short hint for your system. On desktop systems there's also a **Start at login** switch, and on iOS the address field.

The main area, headed "Where links go", lists your **Rules** and your **Browsers**. In the browser list you can move browsers earlier or later, which sets their order in the picker, and hide the ones you never use. Hidden browsers stay on the home screen so you can bring them back.

Closing the home window only hides it. Browzy keeps running in the background so it can take the next link. On desktop systems a tray icon offers **Open**, **Start at login** and **Quit**, and on macOS clicking the Dock icon brings the window back.

## Becoming the default browser

Each system guards this setting, so Browzy can only take you to the right place and you confirm it there.

| System | What Set as default does |
|---|---|
| macOS | Opens Desktop & Dock in System Settings, where you choose Browzy as the default web browser |
| Windows 10/11 | Registers Browzy as a browser, then opens Settings > Default apps so you can pick it for HTTP and HTTPS |
| Linux | Writes a desktop entry and makes Browzy the `xdg-mime` handler for http and https |
| Android 10+ | Shows the system prompt for the browser role; older versions open the default-apps settings |
| iOS | Opens Browzy's page in Settings; shipping as a default browser needs Apple's browser entitlement |

## Finding browsers

Browzy builds its browser list fresh each time the picker opens, so newly installed browsers show up without a restart.

- **macOS:** `.app` bundles in `/Applications` and `~/Applications` that match a known browser: Chrome, Edge, Brave, Vivaldi, Opera, Arc, Firefox, Zen, LibreWolf, Safari, Dia and others.
- **Windows:** browsers registered with the system under `StartMenuInternet`.
- **Linux:** `.desktop` entries in the XDG data folders, including Flatpak and Snap exports.
- **Android:** every app that can open an https link, apart from Browzy itself.
- **iOS:** Chrome, Firefox, Brave and Edge, found by checking whether their URL schemes are installed.

Profiles are read from each browser's own data: the `Local State` file for Chromium browsers, `profiles.ini` for Firefox-family browsers, and AppleScript for Dia. Phones have no profiles.

Private mode is offered only where Browzy knows the right flag: Chromium and Firefox-family browsers on desktop, Mozilla apps on Android, and Firefox and Brave on iOS.

## Where settings are kept

Everything Browzy remembers is in one JSON file: your rules, your browser order and the browsers you've hidden.

- macOS: `~/Library/Application Support/com.varun.browzy/config.json`
- Windows: `%APPDATA%\com.varun.browzy\config.json`
- Linux: `~/.config/com.varun.browzy/config.json`

The file is written to a temporary file first and then renamed into place, so a crash in the middle of saving can't leave half a file. If the file is missing or can't be read, Browzy starts with no rules.

## Safety

A default browser receives links from every app on the machine, so Browzy treats each one as untrusted.

- Only web links and local web pages get through, as described above.
- The link is checked when it arrives and again just before it opens.
- The browser, profile and private setting are looked up on the Rust side rather than taken from the picker window.
- Browsers are started with an argument list, never a shell command line, and a link can't pass for a browser flag.
- On Windows, the PowerShell script that pulls browser icons gets file paths as arguments, never as code.
- On Linux, a desktop entry's `Exec` line is split into words and run directly.

## Platform summary

| Platform | Picker | Profiles | Private windows | Default browser |
|---|---|---|---|---|
| macOS | Ring at the pointer | Chromium, Firefox-family, Dia | Yes | Yes |
| Windows 10/11 | Ring at the pointer | Chromium, Firefox-family | Yes | Yes |
| Linux | Ring at the pointer | Chromium, Firefox-family | Yes | Yes |
| Android 7+ | Sheet in the app | No | Mozilla apps | Yes |
| iOS 15+ | Built-in browser, then "Open in..." | No | Firefox, Brave | Only with Apple's entitlement |

## Further reading

- [platforms.md](platforms.md): how each system finds browsers, opens links and sets the default.
- [architecture.md](architecture.md): how a link moves through the code, file by file.
- [building.md](building.md): building and testing for each platform.
