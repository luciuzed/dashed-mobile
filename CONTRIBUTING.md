# Contributing to Dashed Mobile

Use the [installation instructions](README.md#installation) for your platform. Run commands from the folder containing `Cargo.toml`. The desktop preview is the quickest way to work on tasks, notes, layout and the timer.

## Run locally

In PowerShell, keep preview data separate from your usual dashboard. Use a fresh folder for a clean first run.

```powershell
$env:DASHED_DEV_DATA_DIR = "$PWD\target\preview-data"
cargo tauri dev
```

The folder override only applies to the desktop debug build. Clearing the database does not clear the focus timer. Use the timer’s reset button for that.

Trunk serves the interface on port 1420. Open the Tauri window to use the database and file dialogs. A browser tab alone has no native commands.

## Where to make a change

| Path | Contents |
| --- | --- |
| `src/ui/` | Widgets, settings, layout interactions and device polling |
| `src/layout.rs` and `src/agenda.rs` | Widget placement and calendar dates |
| `src/note.rs` | Drafts, file actions and keyboard shortcuts |
| `style.css` | Themes, layout and touch targets |
| `crates/model/` | Data exchanged between the interface and native code |
| `src-tauri/src/` | Commands, SQLite storage and text file handling |
| `src-tauri/device/` | Rust bridge, Kotlin Android plugin and Swift iOS plugin |

Keep the existing app identifier and test upgrades with disposable data. If you change storage, add a test that opens an earlier database and reads the saved values after a restart.

## Check your changes

Install the Rust formatter and linter if needed.

```sh
rustup component add rustfmt clippy
```

Run the checks from the project folder.

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --target wasm32-unknown-unknown --locked -- -D warnings
trunk build --release --locked
```

Use a short test for each behavior you change. Include a failure case, such as canceling a file picker or refusing permission. Check that the app recovers without losing the current draft.

## Test on a device

Start an emulator or connect your test phone. Run `cargo tauri android dev` on Android or `cargo tauri ios dev` on a Mac with the iOS project initialized.

- Move and resize a widget, add a photo and save. Reopen the app and check the layout. Repeat with **Cancel**.
- Add and complete a task. Type a note, switch apps and return. Check that both changes survived.
- Open a text file, make a change and save a copy. Open the copy again. Check that canceling the picker leaves the draft in place.
- Deny calendar access, then grant it using test calendars. Hide a source and go offline. The month grid should stay visible and events should disappear.
- On Android, try Now Playing with and without notification access. Check the buttons with an active player, then stop playback.
- Check light and dark themes on a narrow phone and a wider screen. On mobile, allow a few seconds for the second CPU reading.

## Android packaging

Each push to `main` runs the [Android Release APK workflow](.github/workflows/android.yml). Once the signed ARM64 APK passes verification, GitHub publishes a release for that commit. The first release is `v1.0.0` with `Dashed_v1.0.0_arm64.apk` attached. Subsequent builds increment the patch number from the highest stable `v1.x.x` tag. The workflow sets the APK version at build time.

Before the first push, add `KEYSTORE_BASE64`, `KEYSTORE_PASSWORD`, `KEY_ALIAS` and `KEY_PASSWORD` under **Settings → Secrets and variables → Actions**. Keep the same signing key for updates.

Run the workflow manually to download a signed APK from the Actions run without publishing a release. For local testing, use the [Android debug build](README.md#installation).

## Report a bug or propose a change

Include your device, operating system, app version, steps to reproduce, expected result and what happened. Remove personal notes, calendar details and account names from screenshots.

Keep pull requests focused on one change. Describe the behavior, list the checks you ran and identify the devices you used. Include before and after screenshots for visible changes.
