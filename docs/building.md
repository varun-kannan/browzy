# Building

Every target needs [Bun](https://bun.sh) and a stable Rust toolchain from [rustup](https://rustup.rs). Install the JavaScript packages from the lockfile:

```bash
bun install --frozen-lockfile
```

`bun run tauri build` builds the front end first on its own. Plain `cargo test` embeds it too, so build it once before testing:

```bash
bun run build
```

```bash
cd src-tauri && cargo test --locked
```

## macOS

Install the Xcode command line tools (`xcode-select --install`), then:

```bash
bun run tauri build --bundles app
```

The app lands in `src-tauri/target/release/bundle/macos/Browzy.app`. Move it to `/Applications` so macOS offers it as a default browser.

## Windows

Install the Visual Studio Build Tools with the "Desktop development with C++" workload. WebView2 ships with Windows 10 and 11.

```bash
bun run tauri build
```

The installers are written under `src-tauri\target\release\bundle\`.

## Linux

On Debian or Ubuntu:

```bash
sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

```bash
bun run tauri build
```

The packages are written under `src-tauri/target/release/bundle/`.

## Android

You need JDK 17, the Android SDK and the NDK. Android Studio installs the SDK; add the NDK from its SDK Manager. Then point the build at them:

```bash
export JAVA_HOME=/path/to/jdk-17
export ANDROID_HOME="$HOME/Library/Android/sdk"
export NDK_HOME="$ANDROID_HOME/ndk/<version>"
```

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
```

A debug APK for 64-bit ARM phones:

```bash
bun run tauri android build --debug --apk --target aarch64
```

It is written to `src-tauri/gen/android/app/build/outputs/apk/universal/debug/`. Release builds need your own signing key, set up in the Android Studio project at `src-tauri/gen/android`.

## iOS

You need Xcode and an iOS simulator runtime.

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```

A simulator build needs no signing:

```bash
bun run tauri ios build --debug --target aarch64-sim
```

For a device, open `src-tauri/gen/apple/browzy.xcodeproj` in Xcode, choose your development team under Signing & Capabilities, and build. To ship as a default browser, see the entitlement steps in [platforms.md](platforms.md#ios).

## CI

`.github/workflows/ci.yml` checks the front end and runs the Rust tests on macOS, Windows and Linux, then builds a debug Android APK and an iOS simulator app. Actions are pinned to commit SHAs.
