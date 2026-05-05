use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use base64::{Engine as _, engine::general_purpose};

static ICON_CACHE: Lazy<Mutex<HashMap<String, String>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub async fn get_cached_icon(path: &str) -> Option<String> {
    let clean_path = path.split(',').next().unwrap_or(path).trim().trim_matches('"');
    
    if clean_path.is_empty() {
        return None;
    }
    
    {
        let cache = ICON_CACHE.lock().unwrap();
        if let Some(cached) = cache.get(clean_path) {
            return Some(cached.clone());
        }
    }
    
    let icon = extract_icon(clean_path).await;
    
    if let Some(ref icon_data) = icon {
        let mut cache = ICON_CACHE.lock().unwrap();
        cache.insert(clean_path.to_string(), icon_data.clone());
    }
    
    icon
}

#[cfg(target_os = "windows")]
async fn extract_icon(path: &str) -> Option<String> {
    if !std::path::Path::new(path).exists() {
        return None;
    }
    
    let ext = std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    
    if ["ico", "png", "jpg", "jpeg", "bmp"].contains(&ext.as_str()) {
        if let Ok(data) = tokio::fs::read(path).await {
            let mime = match ext.as_str() {
                "jpg" | "jpeg" => "image/jpeg",
                "png" => "image/png",
                "ico" => "image/x-icon",
                "bmp" => "image/bmp",
                _ => "image/png",
            };
            return Some(format!("data:{};base64,{}", mime, general_purpose::STANDARD.encode(&data)));
        }
    }
    
    extract_exe_icon(path).await
}

#[cfg(target_os = "windows")]
async fn extract_exe_icon(path: &str) -> Option<String> {
    use std::mem;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ExtractIconW;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::Foundation::*;
    
    unsafe {
        let path_wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        
        let hicon = ExtractIconW(
            None,
            PCWSTR(path_wide.as_ptr()),
            0
        );
        
        if hicon.is_invalid() {
            return None;
        }
        
        let hdc = GetDC(HWND::default());
        if hdc.is_invalid() {
            let _ = DestroyIcon(hicon);
            return None;
        }
        
        let mem_dc = CreateCompatibleDC(hdc);
        if mem_dc.is_invalid() {
            let _ = ReleaseDC(HWND::default(), hdc);
            let _ = DestroyIcon(hicon);
            return None;
        }
        
        let bitmap = CreateCompatibleBitmap(hdc, 64, 64);
        if bitmap.is_invalid() {
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(HWND::default(), hdc);
            let _ = DestroyIcon(hicon);
            return None;
        }
        
        let old_bitmap = SelectObject(mem_dc, bitmap);
        
        let brush = GetSysColorBrush(COLOR_WINDOW);
        let rect = RECT { left: 0, top: 0, right: 64, bottom: 64 };
        FillRect(mem_dc, &rect, brush);
        
        let _ = DrawIconEx(
            mem_dc,
            0, 0,
            hicon,
            64, 64,
            0,
            HBRUSH::default(),
            DI_NORMAL
        );
        
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: 64,
                biHeight: -(64i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: 0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [RGBQUAD::default(); 1],
        };
        
        let mut pixels: Vec<u8> = vec![0u8; 64 * 64 * 4];
        
        let result = GetDIBits(
            mem_dc,
            bitmap,
            0,
            64,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS
        );
        
        let _ = SelectObject(mem_dc, old_bitmap);
        let _ = DeleteObject(bitmap);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(HWND::default(), hdc);
        let _ = DestroyIcon(hicon);
        
        if result == 0 {
            return None;
        }
        
        for chunk in pixels.chunks_exact_mut(4) {
            let b = chunk[0];
            chunk[0] = chunk[2];
            chunk[2] = b;
            chunk[3] = 255;
        }
        
        let mut png_data: Vec<u8> = Vec::new();
        {
            use std::io::Cursor;
            let mut encoder = png::Encoder::new(Cursor::new(&mut png_data), 64, 64);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().ok()?;
            writer.write_image_data(&pixels).ok()?;
        }
        
        Some(format!("data:image/png;base64,{}", general_purpose::STANDARD.encode(&png_data)))
    }
}

#[cfg(not(target_os = "windows"))]
async fn extract_icon(_path: &str) -> Option<String> {
    None
}
