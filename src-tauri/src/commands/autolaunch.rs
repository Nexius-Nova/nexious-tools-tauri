use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

#[tauri::command]
pub async fn set_auto_launch(app: AppHandle, enable: bool) -> Result<bool, String> {
    if enable {
        match app.autolaunch().enable() {
            Ok(_) => Ok(true),
            Err(e) => Err(format!("Failed to enable auto launch: {}", e)),
        }
    } else {
        match app.autolaunch().disable() {
            Ok(_) => Ok(true),
            Err(e) => Err(format!("Failed to disable auto launch: {}", e)),
        }
    }
}

#[tauri::command]
pub async fn get_auto_launch(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}
