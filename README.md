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
