use dashed_model::{Agenda, Fault, Reply, SystemStats};
use tauri::{
    Manager, Runtime,
    plugin::{Builder, TauriPlugin},
};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_dashed_device);

pub struct Device<R: Runtime = tauri::Wry> {
    #[cfg(mobile)]
    handle: tauri::plugin::PluginHandle<R>,
    #[cfg(not(mobile))]
    runtime: std::marker::PhantomData<fn() -> R>,
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("dashed-device")
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            let handle =
                api.register_android_plugin("app.stilldashboard.device", "DevicePlugin")?;
            #[cfg(target_os = "ios")]
            let handle = api.register_ios_plugin(init_plugin_dashed_device)?;
            #[cfg(not(mobile))]
            let _ = api;

            app.manage(Device::<R> {
                #[cfg(mobile)]
                handle,
                #[cfg(not(mobile))]
                runtime: std::marker::PhantomData,
            });
            Ok(())
        })
        .build()
}

impl<R: Runtime> Device<R> {
    pub fn system_stats(&self) -> Reply<SystemStats> {
        #[cfg(mobile)]
        return self
            .handle
            .run_mobile_plugin("systemStats", ())
            .map_err(|_| Fault::new("Could not read device statistics."));
        #[cfg(not(mobile))]
        Err(Fault::new(
            "Device statistics are available on Android and iOS.",
        ))
    }

    pub fn agenda(&self, start_ms: i64, end_ms: i64, request: bool) -> Reply<Agenda> {
        #[cfg(mobile)]
        return self
            .handle
            .run_mobile_plugin(
                "agenda",
                serde_json::json!({ "startMs": start_ms, "endMs": end_ms, "request": request }),
            )
            .map_err(|_| Fault::new("Could not read calendars from this device."));

        #[cfg(not(mobile))]
        {
            let _ = (start_ms, end_ms, request);
            Ok(Agenda::default())
        }
    }

    #[cfg(target_os = "android")]
    pub fn pick_document(
        &self,
        create: bool,
        name: Option<&str>,
    ) -> Reply<Option<serde_json::Value>> {
        self.handle
            .run_mobile_plugin(
                "pickDocument",
                serde_json::json!({ "create": create, "name": name }),
            )
            .map_err(|_| {
                Fault::new("Could not open the system file picker. Your draft is still available.")
            })
    }

    #[cfg(target_os = "ios")]
    pub fn export_document(&self, path: &str) -> Reply<bool> {
        self.handle
            .run_mobile_plugin("exportDocument", serde_json::json!({ "path": path }))
            .map_err(|_| {
                Fault::new("Could not export the document. Your draft is still available.")
            })
    }
}
