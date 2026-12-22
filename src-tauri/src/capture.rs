//! 영역 캡처. macOS 는 기본 screencapture 의 드래그 선택, Windows 는 자체 선택 창을 쓴다.

use tauri::AppHandle;

#[cfg(windows)]
#[path = "windows/capture.rs"]
pub mod win;

const MAX_PIXEL: u32 = 2000;

#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

/// 요청 창 없이 화면 기록 권한만 확인한다.
pub fn has_permission() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        CGPreflightScreenCaptureAccess()
    }
    #[cfg(not(target_os = "macos"))]
    cfg!(windows)
}

/// 화면 기록 권한 확인. 없으면 시스템 요청 창을 띄운다.
pub fn ensure_permission() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        CGPreflightScreenCaptureAccess() || CGRequestScreenCaptureAccess()
    }
    #[cfg(not(target_os = "macos"))]
    cfg!(windows)
}

/// Esc 로 취소하면 None.
#[cfg(not(windows))]
pub fn select_region(_: &AppHandle) -> Option<Vec<u8>> {
    let path = std::env::temp_dir().join(format!("snapi-{}.png", std::process::id()));
    let _ = std::fs::remove_file(&path);
    std::process::Command::new("/usr/sbin/screencapture")
        .args(["-i", "-s", "-x", "-t", "png"])
        .arg(&path)
        .status()
        .ok()?;
    let data = std::fs::read(&path).ok();
    let _ = std::fs::remove_file(&path); // 캡처 파일은 바로 삭제
    data.map(downscale)
}

/// Esc 로 취소하면 None.
#[cfg(windows)]
pub fn select_region(app: &AppHandle) -> Option<Vec<u8>> {
    let mut png = std::io::Cursor::new(Vec::new());
    win::select(app)?.write_to(&mut png, image::ImageFormat::Png).ok()?;
    Some(downscale(png.into_inner()))
}

/// 전송 용량과 비용을 줄이기 위해 긴 변을 제한한다.
fn downscale(png: Vec<u8>) -> Vec<u8> {
    let Ok(img) = image::load_from_memory(&png) else {
        return png;
    };
    if img.width().max(img.height()) <= MAX_PIXEL {
        return png;
    }
    let mut out = std::io::Cursor::new(Vec::new());
    match img
        .resize(MAX_PIXEL, MAX_PIXEL, image::imageops::FilterType::Lanczos3)
        .write_to(&mut out, image::ImageFormat::Png)
    {
        Ok(()) => out.into_inner(),
        Err(_) => png,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_capture_is_limited_to_max_pixel() {
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(4000, 1000)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let out = image::load_from_memory(&downscale(png.into_inner())).unwrap();
        assert_eq!((out.width(), out.height()), (2000, 500));
    }
}
