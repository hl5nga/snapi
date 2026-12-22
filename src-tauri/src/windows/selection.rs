//! Windows 의 선택 읽기와 바꿔 넣기. Ctrl+C / Ctrl+V 를 보내고 클립보드를 되돌린다.

use arboard::Clipboard;
use std::{thread::sleep, time::Duration};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND},
    System::{
        DataExchange::GetClipboardSequenceNumber,
        Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION},
    },
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL,
            VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
        },
        WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow},
    },
};

const KEY_C: u16 = 0x43;
const KEY_V: u16 = 0x56;

pub fn ensure_permission() -> bool {
    true
}

pub fn has_permission() -> bool {
    true
}

pub fn copy_text(text: &str) {
    if let Ok(mut clipboard) = Clipboard::new() {
        let _ = clipboard.set_text(text);
    }
}

/// 지금 앞에 있는 창. Snapi 자신이면 None. `pid` 에는 창 핸들을 담는다.
pub fn origin() -> Option<super::Origin> {
    let window = unsafe { GetForegroundWindow() };
    if window.is_null() {
        return None;
    }
    let mut process = 0u32;
    unsafe { GetWindowThreadProcessId(window, &mut process) };
    (process != std::process::id()).then(|| super::Origin {
        pid: window as isize as i32,
        app: program(process),
        editable: None,
    })
}

/// 앱별 설정에 쓰는 실행 파일 이름. 예: "zalo.exe"
fn program(process: u32) -> String {
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    let found = unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
        if handle.is_null() {
            return "windows".into();
        }
        let found = QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut length);
        CloseHandle(handle);
        found != 0
    };
    let path = String::from_utf16_lossy(&buffer[..length as usize]);
    match path.rsplit('\\').next() {
        Some(name) if found && !name.is_empty() => name.to_lowercase(),
        _ => "windows".into(),
    }
}

/// 글이나 그림이 있던 클립보드는 되돌린다. 다른 형식은 보관하지 못한다.
enum Saved {
    Text(String),
    Image(arboard::ImageData<'static>),
    Other,
}

fn backup(clipboard: &mut Clipboard) -> Saved {
    if let Ok(text) = clipboard.get_text() {
        return Saved::Text(text);
    }
    clipboard.get_image().map(Saved::Image).unwrap_or(Saved::Other)
}

fn restore(clipboard: &mut Clipboard, saved: Saved) {
    let _ = match saved {
        Saved::Text(text) => clipboard.set_text(text),
        Saved::Image(image) => clipboard.set_image(image),
        Saved::Other => clipboard.clear(),
    };
}

pub fn read() -> Option<String> {
    wait_for_modifiers();
    let mut clipboard = Clipboard::new().ok()?;
    let saved = backup(&mut clipboard);
    let before = unsafe { GetClipboardSequenceNumber() };
    press_control(KEY_C);
    for _ in 0..30 {
        if unsafe { GetClipboardSequenceNumber() } != before {
            break;
        }
        sleep(Duration::from_millis(20));
    }
    if unsafe { GetClipboardSequenceNumber() } == before {
        return None; // 선택된 것이 없음
    }
    sleep(Duration::from_millis(30));
    let text = clipboard.get_text().ok();
    restore(&mut clipboard, saved);
    text.filter(|t| !t.trim().is_empty())
}

/// 원래 창을 앞으로 가져와, 선택이 그대로일 때만 붙여 넣는다. Enter 는 누르지 않는다.
pub fn replace(window: i32, original: &str, replacement: &str) -> bool {
    let window = window as isize as HWND;
    unsafe { SetForegroundWindow(window) };
    sleep(Duration::from_millis(200));
    let in_front = || unsafe { GetForegroundWindow() } == window;
    if !in_front() || read().as_deref() != Some(original) {
        return false;
    }
    let Ok(mut clipboard) = Clipboard::new() else {
        return false;
    };
    let saved = backup(&mut clipboard);
    if clipboard.set_text(super::keep_edges(original, replacement)).is_err() || !in_front() {
        return false;
    }
    press_control(KEY_V);
    sleep(Duration::from_millis(500)); // 앱이 클립보드를 읽은 뒤에 되돌린다
    restore(&mut clipboard, saved);
    true
}

/// 단축키에서 손을 뗄 때까지 잠시 기다린다 (최대 1초).
fn wait_for_modifiers() {
    let held = |key: u16| unsafe { GetAsyncKeyState(i32::from(key)) } < 0;
    for _ in 0..50 {
        if ![VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN].into_iter().any(held) {
            break;
        }
        sleep(Duration::from_millis(20));
    }
}

fn press_control(key: u16) {
    wait_for_modifiers();
    let input = |key: u16, flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: key, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 },
        },
    };
    let events = [
        input(VK_CONTROL, 0),
        input(key, 0),
        input(key, KEYEVENTF_KEYUP),
        input(VK_CONTROL, KEYEVENTF_KEYUP),
    ];
    unsafe { SendInput(events.len() as u32, events.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
}
