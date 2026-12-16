<h1 align="center">
  <img src="docs/images/wordmark-dark.svg" width="175" alt="Dashed Mobile">
</h1>

<p align="center"><em>A personal Android and iOS dashboard for your day.</em></p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/badge/Download-Android_APK-0078D4?style=flat-square&amp;logo=github&amp;logoColor=white" alt="Download the Android APK"></a>
  <a href="https://github.com/luciuzed/dashed"><img src="https://img.shields.io/badge/Desktop-Windows-0078D4?style=flat-square&amp;logo=github&amp;logoColor=white" alt="Dashed desktop for Windows on GitHub"></a>
  <a href="#development-and-publishing"><img src="https://img.shields.io/badge/Build-From_source-386BED?style=flat-square" alt="Build Dashed Mobile from source"></a>
</p>

<p align="center">
  <img src="docs/images/screenshot1.png" width="280" alt="Dashed dashboard with the clock, focus timer, playback controls, and system stats">
  <img src="docs/images/screenshot2.png" width="280" alt="Dashed notepad and calendar with upcoming events">
</p>

## About Dashed Mobile

Dashed brings a clock, tasks, a notepad, a focus timer, a calendar, and system stats into one dashboard. On Android, Now Playing shows and controls the active media session after you grant notification access. Choose Light, Dark, or System appearance and arrange widgets on a dashboard that stacks on phones and uses multiple columns on wider screens.

Tasks, the active notepad draft, photo copies, layout, and appearance stay on your device. The month view works offline. When online, connect device calendars in Settings to see a read-only agenda for the next 14 days, including events from synced Google calendars.

## Install on Android

Download `Dashed_v1.0.1_arm64.apk` from [GitHub Releases](../../releases), open it on your phone, and follow the installation prompts. The APK targets 64-bit ARM devices running Android 7.0 or later. For iOS 17 and later, see the source build instructions below.

<details open>
<summary><strong>Arrange widgets and add images</strong></summary>

1. Tap **Edit layout** beside the appearance control. Drag a move handle to reposition a widget, or pull a border or corner to resize it.
2. Tap **Add image** and choose a photo. Dashed fits the photo into a widget-sized frame. Resize the frame to crop the photo to fill it.
3. Tap **Done** to save the arrangement and photo copies on your device, or **Cancel** to discard the edits.

</details>

<details>
<summary><strong>Save notes to a file</strong></summary>

The Notepad keeps a local draft as you type. Use **Open** to read a plain-text file, or **Save** or **Save as** to write it. Android can update a writable linked document, and iOS exports through Files. The editor preserves UTF-8, BOM-marked UTF-16, and line endings for documents up to 2 MiB of decoded text.

</details>

## Built With

### Frontend

Dashed Mobile uses Yew for its Rust interface. Trunk bundles it as WebAssembly for the device webview.

![Yew](https://img.shields.io/badge/Yew-006D5B?style=for-the-badge)
![WebAssembly](https://img.shields.io/badge/WebAssembly-654FF0?style=for-the-badge&logo=webassembly&logoColor=white)
![Trunk](https://img.shields.io/badge/Trunk-386BED?style=for-the-badge)

### Mobile

Rust and Tauri run the dashboard and store its data in SQLite. Kotlin and Swift connect the app to Android and iOS features.

![Rust](https://img.shields.io/badge/Rust-202020?style=for-the-badge&logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)
![SQLite](https://img.shields.io/badge/SQLite-003B57?style=for-the-badge&logo=sqlite&logoColor=white)

## Development and publishing

<details>
<summary><strong>Run locally and test</strong></summary>

Install stable Rust, Trunk, and Tauri CLI 2.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
```

For Android, install JDK 17, Android SDK Platform 36, Android SDK Build-Tools 36, and NDK r28 or later. Set `JAVA_HOME`, `ANDROID_HOME`, and `NDK_HOME`, then connect a device or start an emulator. [Tauri Android prerequisites](https://v2.tauri.app/start/prerequisites/#android)

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo tauri android dev
```

For iOS 17 and later, use a Mac with Xcode and an iOS simulator runtime. The commands below target Apple Silicon simulators. For a physical device, add the `aarch64-apple-ios` target and configure the development team in Xcode or through `APPLE_DEVELOPMENT_TEAM`. [Tauri iOS prerequisites](https://v2.tauri.app/start/prerequisites/#ios)

```sh
rustup target add aarch64-apple-ios-sim
cargo tauri ios init
cargo tauri ios dev
```

On Windows, run `cargo tauri dev` to preview the dashboard. Test device calendar access, playback, and system stats on their supported mobile platforms. [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows)

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings
trunk build --release --locked
```

</details>

<details>
<summary><strong>Build a debug APK</strong></summary>

For local testing, run `cargo tauri android build --apk --debug --target aarch64 --split-per-abi`. The debug APK is written to `src-tauri/gen/android/app/build/outputs/apk/arm64/debug`. Use `--target x86_64` for an x86 emulator.

</details>

Dashed bundles Geist, JetBrains Mono, and Lucide icons under their respective licenses. [Third-party notices](assets/third-party-notices.txt)
