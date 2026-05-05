use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use regex::Regex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub name: String,
    pub url: String,
    #[serde(rename = "icon")]
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserPath {
    pub browser: String,
    pub path: String,
}

#[tauri::command]
pub async fn import_browser_bookmarks(app: tauri::AppHandle) -> Option<Vec<Bookmark>> {
    use tauri_plugin_dialog::DialogExt;
    
    let file_path = app.dialog()
        .file()
        .add_filter("Bookmark Files", &["html", "json"])
        .add_filter("HTML Bookmarks", &["html", "htm"])
        .add_filter("JSON Bookmarks", &["json"])
        .add_filter("All Files", &["*"])
        .blocking_pick_file()?;
    
    let path = file_path.to_string();
    let ext = std::path::Path::new(&path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    
    let content = fs::read_to_string(&path).ok()?;
    
    if ext == "json" {
        Some(parse_chrome_bookmarks(&content))
    } else {
        Some(parse_bookmarks_html(&content))
    }
}

#[tauri::command]
pub fn get_browser_bookmarks_path() -> Vec<BrowserPath> {
    #[cfg(target_os = "windows")]
    {
        let local_app_data = std::env::var("LOCALAPPDATA").unwrap_or_default();
        
        let paths = vec![
            ("Chrome", PathBuf::from(&local_app_data).join("Google").join("Chrome").join("User Data").join("Default").join("Bookmarks")),
            ("Edge", PathBuf::from(&local_app_data).join("Microsoft").join("Edge").join("User Data").join("Default").join("Bookmarks")),
            ("Brave", PathBuf::from(&local_app_data).join("BraveSoftware").join("Brave-Browser").join("User Data").join("Default").join("Bookmarks")),
        ];
        
        let result: Vec<BrowserPath> = paths.into_iter()
            .filter(|(_, p)| {
                let exists = p.exists();
                exists
            })
            .map(|(browser, path)| BrowserPath {
                browser: browser.to_string(),
                path: path.to_string_lossy().to_string(),
            })
            .collect();
        
        result
    }
    
    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

#[tauri::command]
pub async fn auto_read_browser_bookmarks(browser: String) -> Option<Vec<Bookmark>> {
    #[cfg(target_os = "windows")]
    {
        let local_app_data = std::env::var("LOCALAPPDATA").unwrap_or_default();
        
        let bookmark_path = match browser.to_lowercase().as_str() {
            "chrome" => PathBuf::from(&local_app_data).join("Google").join("Chrome").join("User Data").join("Default").join("Bookmarks"),
            "edge" => PathBuf::from(&local_app_data).join("Microsoft").join("Edge").join("User Data").join("Default").join("Bookmarks"),
            "brave" => PathBuf::from(&local_app_data).join("BraveSoftware").join("Brave-Browser").join("User Data").join("Default").join("Bookmarks"),
            _ => return None,
        };
        
        if !bookmark_path.exists() {
            return None;
        }
        
        let content = fs::read_to_string(&bookmark_path).ok()?;
        Some(parse_chrome_bookmarks(&content))
    }
    
    #[cfg(not(target_os = "windows"))]
    {
        let _ = browser;
        None
    }
}

fn parse_bookmarks_html(html: &str) -> Vec<Bookmark> {
    let mut bookmarks = Vec::new();
    let re = Regex::new(r#"<DT><A\s+([^>]+)>([^<]+)</A>"#).unwrap();
    
    for cap in re.captures_iter(html) {
        let attrs = &cap[1];
        let name = cap[2].trim();
        
        let href_re = Regex::new(r#"HREF="([^"]+)""#).unwrap();
        let icon_re = Regex::new(r#"ICON="([^"]*)""#).unwrap();
        
        if let Some(href_cap) = href_re.captures(attrs) {
            let url = href_cap[1].to_string();
            let icon = icon_re.captures(attrs)
                .map(|c| c[1].to_string())
                .unwrap_or_default();
            
            if (url.starts_with("http://") || url.starts_with("https://")) && !name.is_empty() {
                bookmarks.push(Bookmark {
                    name: name.to_string(),
                    url,
                    icon,
                });
            }
        }
    }
    
    bookmarks
}

fn parse_chrome_bookmarks(json: &str) -> Vec<Bookmark> {
    let mut bookmarks = Vec::new();
    
    fn extract_bookmarks(node: &serde_json::Value, bookmarks: &mut Vec<Bookmark>) {
        if let Some(_obj) = node.as_object() {
            if node.get("type").and_then(|t| t.as_str()) == Some("url") {
                if let Some(url) = node.get("url").and_then(|u| u.as_str()) {
                    let name = node.get("name")
                        .and_then(|n| n.as_str())
                        .unwrap_or(url)
                        .to_string();
                    let icon = node.get("favicon")
                        .or_else(|| node.get("icon"))
                        .and_then(|i| i.as_str())
                        .unwrap_or("")
                        .to_string();
                    
                    bookmarks.push(Bookmark { name, url: url.to_string(), icon });
                }
            }
            
            if let Some(children) = node.get("children").and_then(|c| c.as_array()) {
                for child in children {
                    extract_bookmarks(child, bookmarks);
                }
            }
        }
    }
    
    if let Ok(data) = serde_json::from_str::<serde_json::Value>(json) {
        if let Some(roots) = data.get("roots") {
            if let Some(roots_obj) = roots.as_object() {
                for root in roots_obj.values() {
                    extract_bookmarks(root, &mut bookmarks);
                }
            }
        }
    }
    
    bookmarks
}
