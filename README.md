# Dashed Mobile

Dashed is a local daily dashboard for Android and iOS. The dashboard UI is Rust compiled to WebAssembly with Yew. Tauri runs the Rust application core and opens the system file pickers. Small Kotlin and Swift adapters read device calendars, handle Android playback, and hand iOS exports to Files. The project uses no Node dependencies.

The dashboard uses the desktop palette, typography, and widget controls. Widgets stack on phones and use two or three columns when there is room. Tap **Edit layout** to move or resize widgets, or use **Add image** to place a photo. Resizing a photo fills its frame, and the remove control appears while editing. Select **Done** to save or **Cancel** to discard your edits.

- **Clock** shows the device’s local time and date.
- **Focus timer** offers 5, 15, 25, 45, and 60-minute sessions with pause, resume, and reset. It keeps time when the app is in the background.
- **Tasks** can be created, renamed, completed, reopened, and deleted. Completed tasks appear in a collapsible group.
- **Notepad** saves a local draft and opens or exports plain-text files through the system picker. Android can update a linked writable document. If it has changed or moved, Save As writes a separate copy. iOS exports through Files. The editor preserves UTF-8 or BOM-marked UTF-16 and original line endings, up to 2 MiB of decoded text.
- **Calendar** shows a navigable month grid with today highlighted, including offline and without an account. When device calendar access is enabled and the app is online, selected calendars add read-only events for the next 14 days, including events from Google accounts synced to the device.
- **Now Playing** uses Android notification access to show and control the active media session. Dashed does not read notification contents.
- **System stats** shows memory use on both mobile platforms, alongside CPU activity on iOS or Dashed’s CPU activity on Android.

Tasks, the draft, layout, photo copies, and settings are stored in a device-local SQLite database. Dashed Mobile has its own app data and does not sync task or note content with desktop installations.

## Run from source

Install current stable Rust, Trunk and Tauri CLI 2.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
```

### Android

To build a signed APK on GitHub, add these repository secrets under **Settings → Secrets and variables → Actions**.

| Secret | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | Base64 encoding of your Android release keystore |
| `ANDROID_KEYSTORE_PASSWORD` | Keystore password |
| `ANDROID_KEY_ALIAS` | Alias of the signing key in the keystore |
| `ANDROID_KEY_PASSWORD` | Signing key password |

Use the same release key for every app update. If this is the first release, generate a keystore with the JDK's `keytool` and keep a backup outside the repository. For a PKCS12 keystore generated with the command below, use the keystore password for both password secrets. [Android app signing](https://developer.android.com/studio/publish/app-signing)

```sh
keytool -genkeypair -keystore dashed-release.keystore -storetype PKCS12 -alias dashed -keyalg RSA -keysize 2048 -validity 10000
```

Open **Actions → Android Release APK → Run workflow**. When the run succeeds, download **Dashed-Mobile-arm64-release** from its **Artifacts** section.

Install JDK 17, Android SDK Platform 36, Android SDK Build-Tools 36, and NDK r28 or newer. Set `JAVA_HOME`, `ANDROID_HOME`, and `NDK_HOME` for your installation, then connect a device or start an emulator. [Tauri Android prerequisites](https://v2.tauri.app/start/prerequisites/#android)

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo tauri android dev
cargo tauri android build --apk --debug --target aarch64 --split-per-abi
```

The last command creates a debug APK for 64-bit ARM phones under `src-tauri/gen/android/app/build/outputs/apk/arm64/debug`. Replace `--target aarch64` with `--target x86_64` for an x86 emulator.

### iOS 17+

Use a Mac with Xcode and the iOS simulator runtime. Install the Rust target that matches your simulator architecture. For physical devices, use `aarch64-apple-ios` and configure the development team in Xcode or with `APPLE_DEVELOPMENT_TEAM`. [Tauri iOS prerequisites](https://v2.tauri.app/start/prerequisites/#ios)

```sh
rustup target add aarch64-apple-ios-sim
cargo tauri ios init
cargo tauri ios dev
```

### Windows preview

Use the Windows Tauri prerequisites, then run the app with the same Rust UI and SQLite storage. Device calendars, playback, and system stats are exercised on their respective phone platforms. [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows)

```powershell
cargo tauri dev
```

## Verification

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings
trunk build --release --locked
```

