mod document;
mod store;

use dashed_model::{Dashboard, Fault, Note, Platform, Preferences, Reply, Task};
use store::Store;
use tauri::{AppHandle, Manager};

async fn work<T: Send + 'static>(action: impl FnOnce() -> Reply<T> + Send + 'static) -> Reply<T> {
    tauri::async_runtime::spawn_blocking(action)
        .await
        .map_err(|_| Fault::new("Dashed could not finish that action."))?
}

#[tauri::command]
async fn dashboard(app: AppHandle) -> Reply<Dashboard> {
    work(move || {
        let store = app.state::<Store>();
        Ok(Dashboard {
            tasks: store.tasks()?,
            note: store.note()?.note,
            preferences: store.preferences()?,
            platform: if cfg!(target_os = "android") {
                Platform::Android
            } else if cfg!(target_os = "ios") {
                Platform::Ios
            } else {
                Platform::Desktop
            },
        })
    })
    .await
}

#[tauri::command]
async fn preferences(app: AppHandle, value: Preferences) -> Reply<Preferences> {
    work(move || app.state::<Store>().set_preferences(value)).await
}

#[tauri::command]
async fn change_task(
    app: AppHandle,
    id: Option<i64>,
    title: Option<String>,
    done: Option<bool>,
    remove: bool,
) -> Reply<Vec<Task>> {
    work(move || app.state::<Store>().change_task(id, title, done, remove)).await
}

#[tauri::command]
async fn save_draft(app: AppHandle, text: String, revision: u64) -> Reply<Note> {
    work(move || app.state::<Store>().save_draft(text, revision)).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let directory = app.path().app_local_data_dir()?;
            #[cfg(all(debug_assertions, desktop))]
            let directory = std::env::var_os("DASHED_DEV_DATA_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or(directory);
            app.manage(Store::new(directory.join("dashboard.sqlite3")));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            dashboard,
            preferences,
            change_task,
            save_draft
        ])
        .run(tauri::generate_context!())
        .expect("Could not start Dashed Mobile");
}
