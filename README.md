# Dashed Mobile

The dashboard shows the local time, runs focus sessions and lets you browse the calendar offline. Choose Dark, Light or System in Settings. Add a task, rename it or check it off. Open Completed to put a task back on your list. Notepad saves the current draft as you type. Tasks, preferences and the draft stay in a local SQLite database.

## Windows preview

Install stable Rust, the MSVC C++ tools, a Windows SDK and WebView2. From the project root, run

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
cargo tauri dev
```

Set `DASHED_DEV_DATA_DIR` to an empty directory in your shell to try the desktop debug build with a separate database. The webview keeps the timer in local storage. The app needs the Tauri host to open its database.

Run the checks from the same directory.

```sh
cargo test --workspace --locked
trunk build --release --locked
```

[Third-party notices](assets/third-party-notices.txt)

## Arrange the dashboard

Select **Edit layout** to move a widget by its handle. Drag an edge or a corner to resize it. Keyboard users can focus a handle and press the arrow keys. Choose **Done** to keep changes or **Cancel** to discard them. Use **Reset arrangement** for the default layout.

Choose **Add image** in the layout editor to keep a local copy of a picture. Resize its frame to crop it. Resetting widget positions keeps the pictures.

## Mobile development

From the project root, install stable Rust, Trunk and Tauri CLI 2.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
```

For Android, use JDK 17, SDK Platform 36, Build Tools 36.0.0 and NDK r28c. Set `JAVA_HOME`, `ANDROID_HOME` and `NDK_HOME` to their installation directories. Build a debug APK for an ARM64 device with

```sh
rustup target add aarch64-linux-android
cargo tauri android build --apk --debug --target aarch64 --split-per-abi
```

On a Mac with Xcode and an iOS 17 or later simulator, run these commands for an Apple Silicon simulator.

```sh
rustup target add aarch64-apple-ios-sim
cargo tauri ios init
cargo tauri ios dev
```

## Text files

Use **Open** to read plain text. Use **Save** to update a writable document or **Save As** for a copy. On iOS choose a destination in Files. If the original changes elsewhere, use **Save As** to keep both versions.

On mobile, **System Stats** refreshes every three seconds. Android reports CPU use by Dashed. iOS reports device CPU use. Both show memory use.

## Agenda

While online, open **Settings** and use **Connect** under Google Calendar. Pick calendars for the next 14 days. Events are read-only. Going offline clears the agenda until the device reconnects. The month grid stays available.

## Now Playing

On Android, choose **Settings**, then **Manage access** to allow notification access. Start playback in a media app. Dashed enables the controls supported by that session.

## Android packaging

Configure KEYSTORE_BASE64, KEYSTORE_PASSWORD, KEY_ALIAS and KEY_PASSWORD as repository Actions secrets. Each push to main publishes the signed ARM64 APK under Releases, starting at v1.0.0. Run the workflow manually to download a test build without publishing it.
