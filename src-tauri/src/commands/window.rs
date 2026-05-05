use tauri::{Manager, AppHandle};
use crate::{set_window_expanded, is_expanded};

#[tauri::command]
pub fn minimize_window(app: AppHandle) {
    match app.get_webview_window("main") {
        Some(window) => {
            if let Err(_) = window.minimize() {
            } else {
            }
        }
        None => {
            eprintln!("[minimize_window] Window 'main' not found");
        }
    }
}

#[tauri::command]
pub fn maximize_window(app: AppHandle) {
    match app.get_webview_window("main") {
        Some(window) => {
            let is_maximized = window.is_maximized().unwrap_or(false);
            if is_maximized {
                if let Err(e) = window.unmaximize() {
                    eprintln!("[maximize_window] Error unmaximizing: {}", e);
                }
            } else {
                if let Err(e) = window.maximize() {
                    eprintln!("[maximize_window] Error maximizing: {}", e);
                }
            }
        }
        None => {
            eprintln!("[maximize_window] Window 'main' not found");
        }
    }
}

#[tauri::command]
pub fn close_window(app: AppHandle) {
    match app.get_webview_window("main") {
        Some(window) => {
            if let Err(e) = window.close() {
                eprintln!("[close_window] Error: {}", e);
            }
        }
        None => {
            eprintln!("[close_window] Window 'main' not found");
        }
    }
}

#[tauri::command]
pub fn expand_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        set_window_expanded(true);
        
        // 先取消最大尺寸限制
        let _ = window.set_max_size::<tauri::Size>(None);
        
        // 设置新的最小尺寸（使用逻辑尺寸）
        let _ = window.set_min_size(Some(tauri::Size::Logical(tauri::LogicalSize {
            width: 900.0,
            height: 600.0,
        })));
        
        // 设置窗口可调整大小
        let _ = window.set_resizable(true);
        let _ = window.set_always_on_top(false);
        
        // 设置窗口大小（使用逻辑尺寸）
        let new_size = tauri::Size::Logical(tauri::LogicalSize {
            width: 1200.0,
            height: 800.0,
        });
        
        match window.set_size(new_size) {
            Ok(_) => {},
            Err(e) => eprintln!("[expand_window] Error setting size: {}", e),
        }
        
        // 居中窗口
        let _ = window.center();
    } else {
        eprintln!("[expand_window] Window 'main' not found");
    }
}

#[tauri::command]
pub fn shrink_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        set_window_expanded(false);
        
        // 如果窗口最大化，先取消最大化
        if window.is_maximized().unwrap_or(false) {
            let _ = window.unmaximize();
        }
        
        // 设置窗口属性
        let _ = window.set_always_on_top(true);
        let _ = window.set_resizable(false);
        
        // 设置最大尺寸限制（使用逻辑尺寸）
        let _ = window.set_max_size(Some(tauri::Size::Logical(tauri::LogicalSize {
            width: 600.0,
            height: 700.0,
        })));
        
        // 设置最小尺寸（使用逻辑尺寸）
        let _ = window.set_min_size(Some(tauri::Size::Logical(tauri::LogicalSize {
            width: 600.0,
            height: 60.0,
        })));
        
        // 设置窗口大小（使用逻辑尺寸）
        let new_size = tauri::Size::Logical(tauri::LogicalSize {
            width: 600.0,
            height: 60.0,
        });
        
        match window.set_size(new_size) {
            Ok(_) => {},
            Err(e) => eprintln!("[shrink_window] Error setting size: {}", e),
        }
        
        // 居中窗口
        let _ = window.center();
    } else {
        eprintln!("[shrink_window] Window 'main' not found");
    }
}

#[tauri::command]
pub fn resize_search_window(app: AppHandle, height: u32) {
    let expanded = is_expanded();
    
    // 只在收缩状态下调整窗口大小
    if !expanded {
        if let Some(window) = app.get_webview_window("main") {
            let new_height = height.clamp(60, 700) as f64;
            let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
                width: 600.0,
                height: new_height,
            }));
        }
    } else {
        
    }
}

#[tauri::command]
pub fn open_external(url: String) {
    let _ = open::that(&url);
}

#[tauri::command]
pub fn open_folder(folder_path: String) {
    let _ = open::that(&folder_path);
}

#[tauri::command]
pub fn open_app(app_path: String) {
    if app_path.starts_with("shell:AppsFolder\\") {
        let _ = open::that(&app_path);
    } else {
        let _ = open::that(&app_path);
    }
}

#[tauri::command]
pub fn is_window_expanded() -> bool {
    is_expanded()
}

#[tauri::command]
pub fn get_app_version(app: AppHandle) -> String {
    app.config().version.clone().unwrap_or_else(|| "1.0.0".to_string())
}
