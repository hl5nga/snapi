//! 앞에 있는 앱에서 드래그해 둔 텍스트를 읽는다. macOS 는 손쉬운 사용 권한이 필요하다.
//! 1) 접근성 API (클립보드를 건드리지 않음) 2) 안 되면 ⌘C 후 클립보드 복원.
//! Windows 는 Ctrl+C 방식만 쓴다.

#[cfg(target_os = "macos")]
pub use mac::{copy_text, ensure_permission, has_permission, insert, origin, read, replace};

#[cfg(windows)]
#[path = "windows/selection.rs"]
mod win;
#[cfg(windows)]
pub use win::{copy_text, ensure_permission, has_permission, origin, read, replace};

/// 글을 선택했던 곳. editable 이 None 이면 알 수 없음.
#[derive(Clone, Debug)]
pub struct Origin {
    pub pid: i32,
    pub app: String, // 번들 ID. Windows 는 실행 파일 이름
    pub editable: Option<bool>,
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn origin() -> Option<Origin> {
    None
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn replace(_: i32, _: &str, _: &str) -> bool {
    false
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn copy_text(_: &str) {}

/// 음성 입력은 macOS 에만 있다.
#[cfg(not(target_os = "macos"))]
pub fn insert(_: i32, _: &str) -> bool {
    false
}

/// 붙여 넣을 글은 원래 선택의 앞뒤 공백·줄바꿈을 그대로 둔다.
#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
fn keep_edges(original: &str, replacement: &str) -> String {
    let start = original.len() - original.trim_start().len();
    let end = original.trim_end().len();
    format!("{}{}{}", &original[..start], replacement.trim(), &original[end.max(start)..])
}

#[cfg(test)]
mod tests {
    #[test]
    fn replacement_keeps_surrounding_whitespace() {
        assert_eq!(super::keep_edges("  안녕\n", "Hi"), "  Hi\n");
        assert_eq!(super::keep_edges("안녕", " Hi "), "Hi");
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn ensure_permission() -> bool {
    false
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn has_permission() -> bool {
    false
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn read() -> Option<String> {
    None
}

#[cfg(target_os = "macos")]
mod mac {
    use core_foundation::{
        base::{CFType, CFTypeRef, TCFType},
        boolean::CFBoolean,
        dictionary::{CFDictionary, CFDictionaryRef},
        string::{CFString, CFStringRef},
    };
    use core_graphics::{
        event::{CGEvent, CGEventFlags, CGEventTapLocation},
        event_source::{CGEventSource, CGEventSourceStateID},
    };
    use objc2::{rc::Retained, runtime::ProtocolObject};
    use objc2_app_kit::{
        NSApplicationActivationOptions, NSRunningApplication, NSWorkspace, NSPasteboard, NSPasteboardItem, NSPasteboardTypeFileURL, NSPasteboardTypeString,
        NSPasteboardWriting,
    };
    use objc2_foundation::{NSArray, NSString};
    use std::{thread::sleep, time::Duration};

    const KEY_C: u16 = 8;
    const KEY_V: u16 = 9;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        static kAXTrustedCheckOptionPrompt: CFStringRef;
        fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
        fn AXIsProcessTrusted() -> bool;
        fn AXUIElementCreateSystemWide() -> CFTypeRef;
        fn AXUIElementCopyAttributeValue(
            element: CFTypeRef,
            attribute: CFStringRef,
            value: *mut CFTypeRef,
        ) -> i32;
        fn CGEventSourceFlagsState(state: i32) -> u64;
        fn AXUIElementIsAttributeSettable(
            element: CFTypeRef,
            attribute: CFStringRef,
            settable: *mut u8,
        ) -> i32;
    }

    pub fn ensure_permission() -> bool {
        unsafe {
            let key = CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt);
            let options = CFDictionary::from_CFType_pairs(&[(key, CFBoolean::true_value())]);
            AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef())
        }
    }

    /// 요청 창 없이 권한만 확인한다.
    pub fn has_permission() -> bool {
        unsafe { AXIsProcessTrusted() }
    }

    pub fn read() -> Option<String> {
        non_blank(via_accessibility()).or_else(|| non_blank(via_copy()))
    }

    fn front() -> Option<(i32, String)> {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        let bundle = app.bundleIdentifier().map(|b| b.to_string()).unwrap_or_default();
        Some((app.processIdentifier(), bundle))
    }

    /// 지금 앞에 있는 앱. Snapi 자신이면 None.
    pub fn origin() -> Option<super::Origin> {
        let (pid, app) = front()?;
        (pid != std::process::id() as i32).then(|| super::Origin { pid, app, editable: editable() })
    }

    /// 초점이 있는 곳이 글을 고칠 수 있는 곳인지. 앱이 알려주지 않으면 None.
    fn editable() -> Option<bool> {
        let system = unsafe { CFType::wrap_under_create_rule(AXUIElementCreateSystemWide()) };
        let focused = attribute(system.as_CFTypeRef(), "AXFocusedUIElement")?;
        let role = attribute(focused.as_CFTypeRef(), "AXRole")?.downcast::<CFString>()?.to_string();
        let settable = |name: &str| {
            let name = CFString::new(name);
            let mut value = 0u8;
            let error = unsafe {
                AXUIElementIsAttributeSettable(focused.as_CFTypeRef(), name.as_concrete_TypeRef(), &mut value)
            };
            error == 0 && value != 0
        };
        match role.as_str() {
            "AXTextField" | "AXTextArea" | "AXComboBox" => {
                Some(settable("AXValue") || settable("AXSelectedText"))
            }
            "AXStaticText" | "AXWebArea" => Some(false),
            _ => None,
        }
    }

    /// 원래 앱을 앞으로 가져와, 선택이 그대로일 때만 붙여 넣는다. Enter 는 누르지 않는다.
    pub fn replace(pid: i32, original: &str, replacement: &str) -> bool {
        let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid) else {
            return false;
        };
        #[allow(deprecated)]
        app.activateWithOptions(NSApplicationActivationOptions::ActivateIgnoringOtherApps);
        let in_front = || front().is_some_and(|(front, _)| front == pid);
        for _ in 0..50 {
            if in_front() {
                break;
            }
            sleep(Duration::from_millis(20));
        }
        sleep(Duration::from_millis(150)); // 앱이 선택 상태를 되살릴 시간
        if !in_front() || read().as_deref() != Some(original) {
            return false;
        }

        let pasteboard = NSPasteboard::generalPasteboard();
        let saved = backup(&pasteboard);
        copy_text(&super::keep_edges(original, replacement));
        let ours = pasteboard.changeCount();
        let pasted = in_front() && press_command(KEY_V).is_some();
        sleep(Duration::from_millis(500)); // 앱이 클립보드를 읽은 뒤에 되돌린다
        if pasted && pasteboard.changeCount() == ours {
            restore(&pasteboard, saved);
        }
        pasted
    }

    #[link(name = "Carbon", kind = "framework")]
    extern "C" {
        fn IsSecureEventInputEnabled() -> u8;
    }

    /// 그 앱이 아직 앞에 있으면 커서 자리에 붙여 넣는다. 암호 칸에서는 넣지 않는다. Enter 는 누르지 않는다.
    pub fn insert(pid: i32, text: &str) -> bool {
        wait_for_modifiers();
        if front().is_none_or(|(front, _)| front != pid) || unsafe { IsSecureEventInputEnabled() } != 0 {
            return false;
        }
        let pasteboard = NSPasteboard::generalPasteboard();
        let saved = backup(&pasteboard);
        copy_text(text);
        let ours = pasteboard.changeCount();
        let pasted = press_command(KEY_V).is_some();
        sleep(Duration::from_millis(500)); // 앱이 클립보드를 읽은 뒤에 되돌린다
        if pasted && pasteboard.changeCount() == ours {
            restore(&pasteboard, saved);
        }
        pasted
    }

    pub fn copy_text(text: &str) {
        let pasteboard = NSPasteboard::generalPasteboard();
        pasteboard.clearContents();
        unsafe { pasteboard.setString_forType(&NSString::from_str(text), NSPasteboardTypeString) };
    }

    fn non_blank(text: Option<String>) -> Option<String> {
        text.filter(|t| !t.trim().is_empty())
    }

    fn attribute(element: CFTypeRef, name: &str) -> Option<CFType> {
        let name = CFString::new(name);
        let mut value: CFTypeRef = std::ptr::null();
        let error = unsafe {
            AXUIElementCopyAttributeValue(element, name.as_concrete_TypeRef(), &mut value)
        };
        (error == 0 && !value.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(value) })
    }

    fn via_accessibility() -> Option<String> {
        let system = unsafe { CFType::wrap_under_create_rule(AXUIElementCreateSystemWide()) };
        let focused = attribute(system.as_CFTypeRef(), "AXFocusedUIElement")?;
        let selected = attribute(focused.as_CFTypeRef(), "AXSelectedText")?;
        selected.downcast::<CFString>().map(|s| s.to_string())
    }

    /// Chrome, Electron 앱 등 접근성 API 로 읽히지 않는 앱을 위한 방법.
    fn via_copy() -> Option<String> {
        wait_for_modifiers();

        let pasteboard = NSPasteboard::generalPasteboard();
        let saved = backup(&pasteboard);
        let before = pasteboard.changeCount();

        press_command(KEY_C)?;
        for _ in 0..30 {
            if pasteboard.changeCount() != before {
                break;
            }
            sleep(Duration::from_millis(20));
        }
        if pasteboard.changeCount() == before {
            return None; // 선택된 것이 없음
        }
        sleep(Duration::from_millis(30));

        // Finder 의 파일 선택은 텍스트로 보지 않는다.
        let is_file = pasteboard
            .types()
            .is_some_and(|types| unsafe { types.containsObject(NSPasteboardTypeFileURL) });
        let text = if is_file {
            None
        } else {
            unsafe { pasteboard.stringForType(NSPasteboardTypeString) }.map(|s| s.to_string())
        };
        restore(&pasteboard, saved);
        text
    }

    /// 단축키의 ⌥⇧⌘ 에서 손을 뗄 때까지 잠시 기다린다 (최대 1초).
    fn wait_for_modifiers() {
        let modifiers = (CGEventFlags::CGEventFlagShift
            | CGEventFlags::CGEventFlagControl
            | CGEventFlags::CGEventFlagAlternate
            | CGEventFlags::CGEventFlagCommand)
            .bits();
        for _ in 0..50 {
            if unsafe { CGEventSourceFlagsState(0) } & modifiers == 0 {
                break;
            }
            sleep(Duration::from_millis(20));
        }
    }

    fn press_command(key: u16) -> Option<()> {
        wait_for_modifiers();
        let source = CGEventSource::new(CGEventSourceStateID::Private).ok()?;
        for down in [true, false] {
            let event = CGEvent::new_keyboard_event(source.clone(), key, down).ok()?;
            event.set_flags(CGEventFlags::CGEventFlagCommand);
            event.post(CGEventTapLocation::HID);
        }
        Some(())
    }

    /// 이미지·파일 등 모든 형식을 보관한다.
    fn backup(pasteboard: &NSPasteboard) -> Vec<Retained<NSPasteboardItem>> {
        let Some(items) = pasteboard.pasteboardItems() else {
            return Vec::new();
        };
        items
            .iter()
            .map(|item| {
                let copy = NSPasteboardItem::new();
                for kind in item.types().iter() {
                    if let Some(data) = item.dataForType(&kind) {
                        copy.setData_forType(&data, &kind);
                    }
                }
                copy
            })
            .collect()
    }

    fn restore(pasteboard: &NSPasteboard, saved: Vec<Retained<NSPasteboardItem>>) {
        pasteboard.clearContents();
        if saved.is_empty() {
            return;
        }
        let writers: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = saved
            .into_iter()
            .map(ProtocolObject::from_retained)
            .collect();
        pasteboard.writeObjects(&NSArray::from_retained_slice(&writers));
    }
}
