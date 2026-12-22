//! Windows 영역 캡처. 투명한 창에서 영역을 고른 뒤 그 부분만 읽는다. 파일을 만들지 않는다.

use std::sync::{
    mpsc::{channel, Sender},
    Mutex,
};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "capture";

/// 고른 영역 (창의 CSS 픽셀)
#[derive(Clone, Copy, serde::Deserialize)]
pub struct Area {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    /// 창 전체의 너비. 화면 픽셀로 바꿀 때 쓴다.
    screen: f64,
}

static WAITING: Mutex<Option<Sender<Option<Area>>>> = Mutex::new(None);

/// 선택 창을 닫고 기다리는 쪽에 알린다. None 은 취소.
pub fn finish(app: &AppHandle, area: Option<Area>) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.destroy();
    }
    if let Some(sender) = WAITING.lock().unwrap().take() {
        let _ = sender.send(area);
    }
}

/// 마우스가 있는 화면에서 영역을 고른다. 메인 스레드가 아닌 곳에서 부른다.
pub fn select(app: &AppHandle) -> Option<image::RgbaImage> {
    let mouse = app.cursor_position().ok()?;
    let monitor = app.monitor_from_point(mouse.x, mouse.y).ok()??;
    let (sender, receiver) = channel();
    *WAITING.lock().unwrap() = Some(sender);

    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("capture.html".into()))
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .build()
        .ok()?;
    let _ = window.set_position(*monitor.position());
    let _ = window.set_size(*monitor.size());
    let _ = window.show();
    let _ = window.set_focus();

    let area = receiver.recv_timeout(std::time::Duration::from_secs(60)).ok().flatten();
    finish(app, None); // 시간이 지나면 창을 치운다
    let area = area.filter(|a| a.width >= 4.0 && a.height >= 4.0 && a.screen > 0.0)?;
    std::thread::sleep(std::time::Duration::from_millis(200)); // 선택 창이 사라진 뒤에 읽는다

    let origin = monitor.position();
    let image = xcap::Monitor::from_point(origin.x + 1, origin.y + 1).ok()?.capture_image().ok()?;
    let scale = f64::from(image.width()) / area.screen;
    let pixel = |v: f64| (v.max(0.0) * scale).round() as u32;
    Some(image::imageops::crop_imm(&image, pixel(area.x), pixel(area.y), pixel(area.width), pixel(area.height)).to_image())
}
