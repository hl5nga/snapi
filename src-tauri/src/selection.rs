//! 앞에 있는 앱에서 드래그해 둔 텍스트를 읽는다. 손쉬운 사용 권한이 필요하다.
//! 1) 접근성 API (클립보드를 건드리지 않음) 2) 안 되면 ⌘C 후 클립보드 복원.

#[cfg(target_os = "macos")]
pub use mac::{ensure_permission, has_permission, read};

#[cfg(not(target_os = "macos"))]
pub fn ensure_permission() -> bool {
    false
}

#[cfg(not(target_os = "macos"))]
pub fn has_permission() -> bool {
    false
}

#[cfg(not(target_os = "macos"))]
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
        NSPasteboard, NSPasteboardItem, NSPasteboardTypeFileURL, NSPasteboardTypeString,
        NSPasteboardWriting,
    };
    use objc2_foundation::NSArray;
    use std::{thread::sleep, time::Duration};

    const KEY_C: u16 = 8;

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
        // 단축키의 ⌥⇧ 에서 손을 뗄 때까지 잠시 기다린다 (최대 1초).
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

        let pasteboard = NSPasteboard::generalPasteboard();
        let saved = backup(&pasteboard);
        let before = pasteboard.changeCount();

        press_command_c()?;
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

    fn press_command_c() -> Option<()> {
        let source = CGEventSource::new(CGEventSourceStateID::Private).ok()?;
        for down in [true, false] {
            let event = CGEvent::new_keyboard_event(source.clone(), KEY_C, down).ok()?;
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
