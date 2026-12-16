<h1 align="center">
  <img src="docs/images/wordmark-dark.svg" width="175" alt="Dashed Mobile">
</h1>

<p align="center"><em>Plan your day, keep a note and start a focus timer on Android or iOS.</em></p>

<p align="center">
  <a href="#installation"><img src="https://img.shields.io/badge/Install-Android_and_iOS-39805B?style=flat-square" alt="Install Dashed Mobile"></a>
  <a href="https://github.com/luciuzed/dashed"><img src="https://img.shields.io/badge/Desktop-Windows-286B48?style=flat-square" alt="Dashed for Windows"></a>
  <a href="CONTRIBUTING.md"><img src="https://img.shields.io/badge/Contribute-Local_setup-386BED?style=flat-square" alt="Contributing to Dashed Mobile"></a>
</p>

<p align="center">
  <img src="docs/images/screenshot1.png" width="280" alt="Clock, focus timer, music controls and system stats on Android">
  <img src="docs/images/screenshot2.png" width="280" alt="Notepad and calendar with upcoming events">
</p>

## About Dashed Mobile

Keep a task list beside your calendar, put a photo under the clock or move the timer to the top of the screen. Widgets stack on phones and spread across columns on wider screens.

Your tasks, draft, photos and layout stay on the device. You can use the month view offline. Connect your calendars to see the next 14 days of events when you’re online.

<br>

## Built with

![Rust](https://img.shields.io/badge/Rust-202020?style=for-the-badge&logo=rust&logoColor=white)
![Yew](https://img.shields.io/badge/Yew-006D5B?style=for-the-badge)
![WebAssembly](https://img.shields.io/badge/WebAssembly-654FF0?style=for-the-badge&logo=webassembly&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)
![SQLite](https://img.shields.io/badge/SQLite-003B57?style=for-the-badge&logo=sqlite&logoColor=white)

Trunk builds the Yew interface. Tauri runs it in the system webview. Kotlin and Swift handle device features, and Dashed creates its SQLite database on first use.

<br>

## Installation

Choose the APK for an ARM64 Android phone or build from source. The iOS build requires a Mac.

<details>
<summary><strong>Install the Android APK</strong></summary>

1. On a 64-bit ARM phone running Android 7 or later, open the [latest release](../../releases/latest).
2. Under **Assets**, download the signed APK ending in `_arm64.apk`.
3. Open the file in Downloads and follow the Android installation prompts.

</details>

<details>
<summary><strong>Build for Android</strong></summary>

Install [Rust](https://rustup.rs/) and the [Android development tools](https://v2.tauri.app/start/prerequisites/#android). Use JDK 17. In Android Studio’s SDK Manager, install Platform 36, Build-Tools 36.0.0, Platform-Tools and NDK 28.2.13676358.

Set `JAVA_HOME` to the JDK folder, `ANDROID_HOME` to the SDK folder and `NDK_HOME` to the versioned NDK folder inside `ndk`. Open a new terminal in the project folder.

```sh
rustup target add wasm32-unknown-unknown aarch64-linux-android
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
```

Build a test APK for an ARM64 phone.

```sh
cargo tauri android build --apk --debug --target aarch64 --split-per-abi
```

Copy `app-arm64-debug.apk` from `src-tauri/gen/android/app/build/outputs/apk/arm64/debug/` to your phone and open it. Debug builds use a local test key. Android requires matching signing keys to update an existing installation.

For an x86-64 emulator, start it in Android Studio and run the following commands.

```sh
rustup target add x86_64-linux-android
cargo tauri android dev
```

</details>

<details>
<summary><strong>Run on iOS</strong></summary>

On an Apple silicon Mac, install [Rust](https://rustup.rs/), Xcode, an iOS 17 or newer simulator runtime and the [Tauri iOS prerequisites](https://v2.tauri.app/start/prerequisites/#ios). Open a terminal in the project folder.

```sh
rustup target add wasm32-unknown-unknown aarch64-apple-ios-sim
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
```

Generate the Xcode project once.

```sh
cargo tauri ios init
```

Start the app and choose a simulator.

```sh
cargo tauri ios dev
```

For a physical iPhone, run `rustup target add aarch64-apple-ios`, select your development team in Xcode, connect the phone and select it when you run `cargo tauri ios dev`.

</details>

<details>
<summary><strong>Preview the dashboard on Windows</strong></summary>

Install [Rust](https://rustup.rs/) and the [Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows), including the C++ build tools and WebView2. Open PowerShell in the project folder.

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
```

Give the preview its own database folder and launch the app.

```powershell
$env:DASHED_DEV_DATA_DIR = "$PWD\target\preview-data"
cargo tauri dev
```

The preview supports tasks, notes, photos, layout changes and the timer. Use a mobile device to check calendar access and system stats. Now Playing runs on Android.

</details>

<br>

## Your first dashboard

1. Enter a task and tap the **+** button. Check it off when you finish. Open the completed list to bring it back.
2. Choose a focus duration and tap **Start**. You can pause, resume or reset the timer.
3. Tap **Edit layout**. Drag a handle to move a widget, or pull an edge or corner to resize it.
4. Tap **Add image** to place a copy of a photo. Resize its frame to crop the copy. Tap **Done** to save or **Cancel** to undo the changes.

<br>

## Work with a text file

The notepad saves a draft on the device as you type. Use **Open** to read a UTF-8 or BOM-marked UTF-16 file up to 2 MiB of decoded text. Dashed remembers the encoding and line endings.

Use **Save** to update a writable linked file on Android or **Save As** to write a copy. If the file changed in another app, save a copy to keep both versions. On iOS, choose an export destination in Files.

<br>

## Configuration

| Setting | What it does |
| --- | --- |
| Appearance | Choose Light, Dark or System. The button beside Settings switches between light and dark. |
| Google Calendar | Tap **Connect** while online and select calendars synced to this device. Dashed reads upcoming events. Disconnect to clear the agenda. |
| Now Playing | On Android, tap **Manage access** and allow notification access. Start playback in a media app to see its available controls. |
| Arrangement | **Reset** restores widget positions and keeps your photo copies. You can add up to 16 images. |

The system stats panel shows memory use and CPU activity. Android measures the app’s CPU use. iOS measures the device’s CPU use.

<br>

## Updates and backups

<details>
<summary><strong>Update the app</strong></summary>

Install an update from the same source over the current version. If Android reports a signing conflict, keep your current installation while you check the signing key. Uninstalling can erase the dashboard.

</details>

<details>
<summary><strong>What should I back up?</strong></summary>

Use **Save As** to keep important notes outside the app. Keep your original photos and any linked documents separately. Dashed has no full dashboard export. Removing the app or clearing its data can erase tasks, the draft, photo copies, the layout and the timer.

For the Windows preview, close the app and copy the entire preview data folder before cleaning `target`. Restore the folder to the same path before restarting. The `dashboard.sqlite3` database contains the dashboard. The timer lives separately in the webview’s local storage.

</details>

<br>

## Contributing

See [Contributing to Dashed Mobile](CONTRIBUTING.md) for the development setup, test commands and tips for reporting a bug.

## License

[Third-party notices](assets/third-party-notices.txt)
