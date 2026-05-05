use tauri::{AppHandle, Manager, Emitter};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use crate::{get_current_shortcut, set_current_shortcut, parse_shortcut};

#[tauri::command]
pub async fn set_global_shortcut(app: AppHandle, accelerator: String) -> Result<bool, String> {
    let current = get_current_shortcut();
    
    if accelerator == current {
        return Ok(true);
    }
    
    let old_shortcut = parse_shortcut(&current).ok();
    let new_shortcut = parse_shortcut(&accelerator).map_err(|e| e)?;
    
    if let Some(old) = old_shortcut {
        let _ = app.global_shortcut().unregister(old);
    }
    
    let handle = app.clone();
    match app.global_shortcut().on_shortcut(new_shortcut, move |_app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            if let Some(window) = handle.get_webview_window("main") {
                if window.is_minimized().unwrap_or(false) {
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                    let _ = window.emit("window-restored", ());
                } else if window.is_visible().unwrap_or(false) {
                    let _ = window.minimize();
                } else {
                    let _ = window.show();
                    let _ = window.set_focus();
                    let _ = window.emit("window-restored", ());
                }
            }
        }
    }) {
        Ok(_) => {
            set_current_shortcut(accelerator);
            Ok(true)
        }
        Err(e) => {
            if let Some(old) = old_shortcut {
                let handle = app.clone();
                let _ = app.global_shortcut().on_shortcut(old, move |_app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        if let Some(window) = handle.get_webview_window("main") {
                            if window.is_minimized().unwrap_or(false) {
                                let _ = window.unminimize();
                                let _ = window.set_focus();
                                let _ = window.emit("window-restored", ());
                            } else if window.is_visible().unwrap_or(false) {
                                let _ = window.minimize();
                            } else {
                                let _ = window.show();
                                let _ = window.set_focus();
                                let _ = window.emit("window-restored", ());
                            }
                        }
                    }
                });
            }
            Err(format!("Failed to register shortcut: {}", e))
        }
    }
}

#[tauri::command]
pub fn get_global_shortcut() -> String {
    get_current_shortcut()
}
