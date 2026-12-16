mod document;
mod store;

use dashed_model::{
    Agenda, Dashboard, DocumentAction, Fault, Note, Platform, Playback, PlaybackAction,
    Preferences, Reply, SystemStats, Task,
};
use store::Store;
use tauri::{AppHandle, Manager};
use tauri_plugin_dashed_device::Device;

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
async fn preferences(app: AppHandle, value: Preferences) -> Reply<Preferences> {
    work(move || app.state::<Store>().set_preferences(value)).await
}

#[tauri::command]
async fn save_draft(app: AppHandle, text: String, revision: u64) -> Reply<Note> {
    work(move || app.state::<Store>().save_draft(text, revision)).await
}

#[tauri::command]
async fn document_action(
    app: AppHandle,
    action: DocumentAction,
    revision: u64,
    discard: bool,
) -> Reply<Option<Note>> {
    work(move || document::action(&app, &app.state::<Store>(), action, revision, discard)).await
}

#[tauri::command]
async fn device_agenda(app: AppHandle, start_ms: i64, end_ms: i64, request: bool) -> Reply<Agenda> {
    if !matches!(end_ms.checked_sub(start_ms), Some(days) if (1..=16 * 86_400_000).contains(&days))
    {
        return Err(Fault::new("Choose a valid agenda date range."));
    }
    work(move || app.state::<Device>().agenda(start_ms, end_ms, request)).await
}

#[tauri::command]
async fn system_stats(app: AppHandle) -> Reply<SystemStats> {
    work(move || app.state::<Device>().system_stats()).await
}

#[tauri::command]
async fn device_playback(app: AppHandle) -> Reply<Playback> {
    work(move || app.state::<Device>().playback()).await
}

#[tauri::command]
async fn playback_settings(app: AppHandle) -> Reply<()> {
    work(move || app.state::<Device>().playback_settings()).await
}

#[tauri::command]
async fn playback_action(app: AppHandle, session: String, action: PlaybackAction) -> Reply<()> {
    work(move || app.state::<Device>().playback_action(session, action)).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dashed_device::init())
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
            change_task,
            preferences,
            save_draft,
            document_action,
            device_agenda,
            system_stats,
            device_playback,
            playback_settings,
            playback_action
        ])
        .run(tauri::generate_context!())
        .expect("Could not start Dashed Mobile");
}
