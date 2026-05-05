use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use tauri::AppHandle;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppInfo {
    pub name: String,
    pub path: String,
    #[serde(rename = "icon")]
    pub icon: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aumid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "installLocation")]
    pub install_location: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
}

const UNINSTALLER_KEYWORDS: &[&str] = &[
    "uninstall", "uninstaller", "unins", "remove", "remover",
    "卸载", "卸载程序", "卸载工具", "移除", "删除程序", "发送至"
];

fn is_uninstaller(app: &AppInfo) -> bool {
    let name_lower = app.name.to_lowercase();
    let path_lower = app.path.to_lowercase();
    
    for keyword in UNINSTALLER_KEYWORDS {
        if name_lower.contains(keyword) {
            return true;
        }
    }
    
    if path_lower.contains("uninstall") || path_lower.contains("unins") {
        return true;
    }
    
    false
}

#[tauri::command]
pub async fn select_file(app: AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    
    let file_path = app.dialog()
        .file()
        .add_filter("Applications", &["exe", "app", "lnk"])
        .add_filter("All Files", &["*"])
        .blocking_pick_file();
    
    file_path.map(|p| p.to_string())
}

#[tauri::command]
pub async fn auto_import_apps() -> Vec<AppInfo> {
    #[cfg(target_os = "windows")]
    {
        let mut apps = Vec::new();
        let mut seen_paths: HashSet<String> = HashSet::new();
        let mut seen_names: HashSet<String> = HashSet::new();
        
        
        match get_desktop_shortcuts().await {
            Ok(desktop_apps) => {
                for app in desktop_apps {
                    let path_lower = app.path.to_lowercase();
                    if !seen_paths.contains(&path_lower) && !seen_names.contains(&app.name.to_lowercase()) {
                        seen_paths.insert(path_lower);
                        seen_names.insert(app.name.to_lowercase());
                        apps.push(app);
                    }
                }
            }
            Err(e) => {
                eprintln!("[auto_import_apps] Error getting desktop shortcuts: {}", e);
            }
        }
        
        match get_start_menu_shortcuts().await {
            Ok(start_menu_apps) => {
                for app in start_menu_apps {
                    let path_lower = app.path.to_lowercase();
                    if !seen_paths.contains(&path_lower) && !seen_names.contains(&app.name.to_lowercase()) {
                        seen_paths.insert(path_lower);
                        seen_names.insert(app.name.to_lowercase());
                        apps.push(app);
                    }
                }
            }
            Err(e) => {
                eprintln!("[auto_import_apps] Error getting start menu shortcuts: {}", e);
            }
        }
        
        match get_registry_apps().await {
            Ok(registry_apps) => {
                for app in registry_apps {
                    let path_lower = app.path.to_lowercase();
                    if !seen_paths.contains(&path_lower) && !seen_names.contains(&app.name.to_lowercase()) {
                        seen_paths.insert(path_lower);
                        seen_names.insert(app.name.to_lowercase());
                        apps.push(app);
                    }
                }
            }
            Err(e) => {
                eprintln!("[auto_import_apps] Error getting registry apps: {}", e);
            }
        }
        
        match get_ms_store_apps().await {
            Ok(store_apps) => {
                for app in store_apps {
                    let name_lower = app.name.to_lowercase();
                    if !seen_names.contains(&name_lower) {
                        seen_names.insert(name_lower);
                        apps.push(app);
                    }
                }
            }
            Err(e) => {
                eprintln!("[auto_import_apps] Error getting Microsoft Store apps: {}", e);
            }
        }
        
        let filtered: Vec<AppInfo> = apps.into_iter().filter(|app| !is_uninstaller(app)).collect();
        filtered
    }
    
    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

#[cfg(target_os = "windows")]
async fn get_desktop_shortcuts() -> Result<Vec<AppInfo>, Box<dyn std::error::Error>> {
    let mut apps = Vec::new();
    
    let desktop_paths = vec![
        PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Desktop"),
        PathBuf::from("C:\\Users\\Public\\Desktop"),
    ];
    
    for desktop_dir in desktop_paths {
        if desktop_dir.exists() {
            match parse_lnk_directory(&desktop_dir, "shortcut").await {
                Ok(mut desktop_apps) => {
                    apps.append(&mut desktop_apps);
                }
                Err(e) => {
                    eprintln!("[get_desktop_shortcuts] Error scanning {:?}: {}", desktop_dir, e);
                }
            }
        }
    }
    Ok(apps)
}

#[cfg(target_os = "windows")]
async fn get_start_menu_shortcuts() -> Result<Vec<AppInfo>, Box<dyn std::error::Error>> {
    let mut apps = Vec::new();
    
    let app_data = std::env::var("APPDATA").unwrap_or_default();
    let program_data = "C:\\ProgramData".to_string();
    
    let start_menu_dirs = vec![
        PathBuf::from(app_data).join("Microsoft").join("Windows").join("Start Menu").join("Programs"),
        PathBuf::from(program_data).join("Microsoft").join("Windows").join("Start Menu").join("Programs"),
    ];
    
    for start_menu_dir in start_menu_dirs {
        if start_menu_dir.exists() {
            match parse_lnk_directory(&start_menu_dir, "startmenu").await {
                Ok(mut start_menu_apps) => {
                    apps.append(&mut start_menu_apps);
                }
                Err(e) => {
                    eprintln!("[get_start_menu_shortcuts] Error scanning {:?}: {}", start_menu_dir, e);
                }
            }
        }
    }
    
    Ok(apps)
}

#[cfg(target_os = "windows")]
async fn parse_lnk_directory(dir: &PathBuf, source: &str) -> Result<Vec<AppInfo>, Box<dyn std::error::Error>> {
    use walkdir::WalkDir;
    
    let mut apps = Vec::new();
    
    for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.extension().map_or(false, |ext| ext == "lnk") {
            if let Some(app) = parse_lnk_file(path, source) {
                apps.push(app);
            }
        }
    }
    
    Ok(apps)
}

#[cfg(target_os = "windows")]
fn parse_lnk_file(path: &std::path::Path, source: &str) -> Option<AppInfo> {
    use lnk::ShellLink;
    use lnk::encoding::WINDOWS_1252;
    
    let shortcut = ShellLink::open(path, WINDOWS_1252).ok()?;
    
    let target = shortcut.link_target()?;
    
    if target.is_empty() || !std::path::Path::new(&target).exists() {
        return None;
    }
    
    if !target.to_lowercase().ends_with(".exe") {
        return None;
    }
    
    let name = path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .to_string();
    
    Some(AppInfo {
        name,
        path: target,
        icon: String::new(),
        version: None,
        publisher: None,
        source: Some(source.to_string()),
        aumid: None,
        install_location: None,
        logo: None,
    })
}

#[cfg(target_os = "windows")]
async fn get_registry_apps() -> Result<Vec<AppInfo>, Box<dyn std::error::Error>> {
    use winreg::RegKey;
    use winreg::enums::*;
    
    let mut apps = Vec::new();
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    
    let uninstall_paths = vec![
        "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
    ];
    
    for base_key in [&hklm, &hkcu] {
        for uninstall_path in &uninstall_paths {
            if let Ok(key) = base_key.open_subkey(uninstall_path) {
                for subkey_name in key.enum_keys().filter_map(|k| k.ok()) {
                    if let Ok(subkey) = key.open_subkey(&subkey_name) {
                        if let Some(app) = parse_registry_app(&subkey) {
                            apps.push(app);
                        }
                    }
                }
            }
        }
    }
    
    Ok(apps)
}

#[cfg(target_os = "windows")]
async fn get_ms_store_apps() -> Result<Vec<AppInfo>, Box<dyn std::error::Error>> {
    use std::process::Command;
    
    let ps_script = r#"
        [Console]::OutputEncoding = [System.Text.Encoding]::UTF8
        $OutputEncoding = [System.Text.Encoding]::UTF8
        
        Get-AppxPackage | Where-Object { $_.SignatureKind -eq 'Store' -and $_.IsFramework -eq $false } | ForEach-Object {
            $app = $_
            try {
                $manifest = Get-AppxPackageManifest -Package $app
                $appxInfo = $manifest.Package.Applications.Application
                
                $name = $manifest.Package.Properties.DisplayName
                if ($name -match '^ms-resource:' -or [string]::IsNullOrEmpty($name)) {
                    $name = $app.Name
                }
                
                $logo = $null
                $logoProp = $manifest.Package.Properties.Logo
                if ($logoProp) {
                    $logoPath = Join-Path $app.InstallLocation $logoProp
                    if (Test-Path $logoPath) {
                        $logo = $logoPath
                    } else {
                        $scaleLogo = $logoProp -replace '\.png$', '.scale-100.png'
                        $scaleLogoPath = Join-Path $app.InstallLocation $scaleLogo
                        if (Test-Path $scaleLogoPath) {
                            $logo = $scaleLogoPath
                        }
                    }
                }
                
                if (-not $logo) {
                    $assetsPath = Join-Path $app.InstallLocation "Assets"
                    if (Test-Path $assetsPath) {
                        $logoFiles = Get-ChildItem -Path $assetsPath -Filter "*.png" -ErrorAction SilentlyContinue | Where-Object { $_.Name -match 'Square44x44|Logo|StoreLogo' } | Select-Object -First 1
                        if ($logoFiles) {
                            $logo = $logoFiles.FullName
                        }
                    }
                }
                
                $exePath = $null
                if ($appxInfo -and $appxInfo.Executable) {
                    $exePath = Join-Path $app.InstallLocation $appxInfo.Executable
                    if (-not (Test-Path $exePath)) {
                        $exePath = $null
                    }
                }
                
                if (-not $exePath) {
                    $exePath = "appx://$($app.PackageFamilyName)"
                }
                
                "$($name)|$($exePath)|$($app.Publisher)|$($app.Version)|$($logo)|$($app.PackageFamilyName)"
            } catch {
                "$($app.Name)|appx://$($app.PackageFamilyName)|$($app.Publisher)|$($app.Version)||$($app.PackageFamilyName)"
            }
        }
    "#;
    
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps_script])
        .output()?;
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut apps = Vec::new();
    
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        
        let parts: Vec<&str> = line.splitn(6, '|').collect();
        if parts.len() >= 2 {
            let name = parts[0].trim().to_string();
            let path = parts[1].trim().to_string();
            let publisher = parts.get(2).map(|s| s.trim().to_string());
            let version = parts.get(3).map(|s| s.trim().to_string());
            let logo = parts.get(4).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            let aumid = parts.get(5).map(|s| s.trim().to_string());
            
            if !name.is_empty() {
                apps.push(AppInfo {
                    name,
                    path,
                    icon: String::new(),
                    version,
                    publisher,
                    source: Some("Microsoft Store".to_string()),
                    aumid,
                    install_location: None,
                    logo,
                });
            }
        }
    }
    
    Ok(apps)
}

#[cfg(target_os = "windows")]
fn parse_registry_app(key: &winreg::RegKey) -> Option<AppInfo> {
    let display_name: String = key.get_value("DisplayName").ok()?;
    let display_icon: Option<String> = key.get_value("DisplayIcon").ok();
    let install_location: Option<String> = key.get_value("InstallLocation").ok();
    let publisher: Option<String> = key.get_value("Publisher").ok();
    let version: Option<String> = key.get_value("DisplayVersion").ok();
    
    let system_component: Option<u32> = key.get_value("SystemComponent").ok();
    if system_component == Some(1) {
        return None;
    }
    
    let release_type: Option<String> = key.get_value("ReleaseType").ok();
    let parent_display_name: Option<String> = key.get_value("ParentDisplayName").ok();
    if release_type.is_some() || parent_display_name.is_some() {
        return None;
    }
    
    let mut exe_path = String::new();
    
    if let Some(icon_path) = display_icon {
        let clean_icon = icon_path.split(',').next().unwrap_or("").trim().trim_matches('"');
        if !clean_icon.is_empty() && std::path::Path::new(clean_icon).exists() {
            exe_path = clean_icon.to_string();
        }
    }
    
    if exe_path.is_empty() {
        if let Some(install_loc) = install_location {
            let clean_install = install_loc.trim_matches('"');
            if std::path::Path::new(clean_install).exists() {
                if let Some(exe) = find_exe_in_dir(clean_install) {
                    exe_path = exe;
                }
            }
        }
    }
    
    if exe_path.is_empty() || !exe_path.to_lowercase().ends_with(".exe") {
        return None;
    }
    
    Some(AppInfo {
        name: display_name,
        path: exe_path,
        icon: String::new(),
        version,
        publisher,
        source: Some("registry".to_string()),
        aumid: None,
        install_location: None,
        logo: None,
    })
}

#[cfg(target_os = "windows")]
fn find_exe_in_dir(dir: &str) -> Option<String> {
    let dir_path = std::path::Path::new(dir);
    let dir_name = dir_path.file_name()?.to_string_lossy().to_lowercase();
    
    for entry in fs::read_dir(dir).ok()? {
        if let Ok(entry) = entry {
            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "exe") {
                let exe_name = path.file_name()?.to_string_lossy().to_lowercase();
                if exe_name.contains(&dir_name) || dir_name.contains(&exe_name.replace(".exe", "")) {
                    return Some(path.to_string_lossy().to_string());
                }
            }
        }
    }
    None
}

#[tauri::command]
pub async fn get_app_icons(apps: Vec<serde_json::Value>) -> std::collections::HashMap<String, Option<String>> {
    use crate::icons::get_cached_icon;
    
    let mut results = std::collections::HashMap::new();
    
    for app in apps {
        if let Some(path) = app.get("path").and_then(|p| p.as_str()) {
            let icon = if path.starts_with("appx://") {
                if let Some(logo) = app.get("logo").and_then(|l| l.as_str()) {
                    get_cached_icon(logo).await
                } else {
                    None
                }
            } else {
                get_cached_icon(path).await
            };
            results.insert(path.to_string(), icon);
        }
    }
    
    results
}

#[tauri::command]
pub async fn get_exe_icon(exe_path: String) -> Option<String> {
    use crate::icons::get_cached_icon;
    get_cached_icon(&exe_path).await
}
