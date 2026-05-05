mod commands;
mod icons;

use tauri::{Manager, Emitter};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tauri_plugin_autostart::MacosLauncher;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use once_cell::sync::Lazy;

static WINDOW_EXPANDED: Lazy<AtomicBool> = Lazy::new(|| AtomicBool::new(false));
static CURRENT_SHORTCUT: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new("Ctrl+Shift+Space".to_string()));
static SERVER_STARTED: Lazy<AtomicBool> = Lazy::new(|| AtomicBool::new(false));

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--flag1", "--flag2"]),
        ))
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let handle = app.handle();
            
            #[cfg(target_os = "windows")]
            {
                if !SERVER_STARTED.load(Ordering::SeqCst) {
                    SERVER_STARTED.store(true, Ordering::SeqCst);
                    start_server(handle);
                }
            }
            
            register_global_shortcut(handle)?;
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::minimize_window,
            commands::maximize_window,
            commands::close_window,
            commands::expand_window,
            commands::shrink_window,
            commands::resize_search_window,
            commands::open_external,
            commands::open_folder,
            commands::open_app,
            commands::select_file,
            commands::auto_import_apps,
            commands::get_app_icons,
            commands::get_exe_icon,
            commands::set_global_shortcut,
            commands::get_global_shortcut,
            commands::set_auto_launch,
            commands::get_auto_launch,
            commands::import_browser_bookmarks,
            commands::get_browser_bookmarks_path,
            commands::auto_read_browser_bookmarks,
            commands::is_window_expanded,
            commands::get_app_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(target_os = "windows")]
fn start_server(app: &tauri::AppHandle) {
    use std::process::Command;
    use std::path::PathBuf;
    
    let resource_path = app.path().resource_dir().unwrap_or_else(|_| PathBuf::from("."));
    let server_path = resource_path.join("dist-server").join("server.cjs");
    
    if server_path.exists() {
        let node_path = std::env::var("NODE_PATH").unwrap_or_else(|_| "node".to_string());
        
        let _child = Command::new(&node_path)
            .arg(&server_path)
            .env("NODE_ENV", "production")
            .env("RESOURCES_PATH", resource_path.to_string_lossy().to_string())
            .env("APP_DATA_DIR", app.path().app_data_dir().unwrap_or_default().to_string_lossy().to_string())
            .spawn()
            .ok();
    }
}

fn register_global_shortcut(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let shortcut_str = CURRENT_SHORTCUT.lock().unwrap().clone();
    let shortcut = parse_shortcut(&shortcut_str)?;
    
    let handle = app.clone();
    
    if let Err(e) = app.global_shortcut().on_shortcut(shortcut, move |_app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            toggle_window_visibility(&handle);
        }
    }) {
        eprintln!("Warning: Failed to register global shortcut '{}': {}", shortcut_str, e);
        eprintln!("The app will continue without the global shortcut. You can change it in settings.");
    }
    
    Ok(())
}

fn parse_shortcut(s: &str) -> Result<Shortcut, String> {
    let parts: Vec<&str> = s.split('+').collect();
    let mut modifiers = Modifiers::empty();
    let mut code = None;
    
    for part in parts {
        let part = part.trim();
        match part.to_lowercase().as_str() {
            "ctrl" | "commandorcontrol" | "cmd" | "command" => {
                modifiers.insert(Modifiers::CONTROL);
            }
            "shift" => {
                modifiers.insert(Modifiers::SHIFT);
            }
            "alt" => {
                modifiers.insert(Modifiers::ALT);
            }
            "super" | "meta" => {
                modifiers.insert(Modifiers::SUPER);
            }
            "space" => {
                code = Some(Code::Space);
            }
            _ => {
                if part.len() == 1 {
                    let c = part.chars().next().unwrap().to_uppercase().next().unwrap();
                    code = match c {
                        'A' => Some(Code::KeyA),
                        'B' => Some(Code::KeyB),
                        'C' => Some(Code::KeyC),
                        'D' => Some(Code::KeyD),
                        'E' => Some(Code::KeyE),
                        'F' => Some(Code::KeyF),
                        'G' => Some(Code::KeyG),
                        'H' => Some(Code::KeyH),
                        'I' => Some(Code::KeyI),
                        'J' => Some(Code::KeyJ),
                        'K' => Some(Code::KeyK),
                        'L' => Some(Code::KeyL),
                        'M' => Some(Code::KeyM),
                        'N' => Some(Code::KeyN),
                        'O' => Some(Code::KeyO),
                        'P' => Some(Code::KeyP),
                        'Q' => Some(Code::KeyQ),
                        'R' => Some(Code::KeyR),
                        'S' => Some(Code::KeyS),
                        'T' => Some(Code::KeyT),
                        'U' => Some(Code::KeyU),
                        'V' => Some(Code::KeyV),
                        'W' => Some(Code::KeyW),
                        'X' => Some(Code::KeyX),
                        'Y' => Some(Code::KeyY),
                        'Z' => Some(Code::KeyZ),
                        '0' => Some(Code::Digit0),
                        '1' => Some(Code::Digit1),
                        '2' => Some(Code::Digit2),
                        '3' => Some(Code::Digit3),
                        '4' => Some(Code::Digit4),
                        '5' => Some(Code::Digit5),
                        '6' => Some(Code::Digit6),
                        '7' => Some(Code::Digit7),
                        '8' => Some(Code::Digit8),
                        '9' => Some(Code::Digit9),
                        _ => return Err(format!("Unknown key: {}", c)),
                    };
                } else {
                    return Err(format!("Unknown key: {}", part));
                }
            }
        }
    }
    
    let code = code.ok_or("No key code specified")?;
    Ok(Shortcut::new(Some(modifiers), code))
}

fn toggle_window_visibility(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let is_minimized = window.is_minimized().unwrap_or(false);
        let is_visible = window.is_visible().unwrap_or(false);
        
        if is_minimized {
            let _ = window.unminimize();
            let _ = window.set_focus();
            let _ = window.emit("window-restored", ());
        } else if is_visible {
            let _ = window.minimize();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
            let _ = window.emit("window-restored", ());
        }
    }
}

pub fn set_current_shortcut(shortcut: String) {
    let mut current = CURRENT_SHORTCUT.lock().unwrap();
    *current = shortcut;
}

pub fn get_current_shortcut() -> String {
    CURRENT_SHORTCUT.lock().unwrap().clone()
}

pub fn set_window_expanded(expanded: bool) {
    WINDOW_EXPANDED.store(expanded, Ordering::SeqCst);
}

pub fn is_expanded() -> bool {
    WINDOW_EXPANDED.load(Ordering::SeqCst)
}
