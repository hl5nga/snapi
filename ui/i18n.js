// 화면 문구. HTML 의 data-i18n 값이 여기의 키다.
const STRINGS = {
  ko: {
    groupTranslate: "번역", groupShortcuts: "단축키", groupPermissions: "권한", groupGeneral: "일반",
    language: "번역 언어", uiLanguage: "화면 언어", engine: "번역 엔진",
    engineApple: "Apple 내장 (기기에서)", engineAi: "AI 모델", appleNote: "인터넷 없이 이 Mac에서 번역합니다",
    model: "모델", apiKey: "API 키", textShortcut: "선택한 텍스트 번역", imageShortcut: "화면 영역 번역", wider: "넓게", narrower: "좁게", pageShortcut: "마우스 아래 본문 가져오기", replace: "교체하기", summarize: "결과 요약", findTasks: "할 일 뽑기", translate: "번역", working: "AI가 정리하는 중…", sendLanguage: "보낼 언어", sendHint: "내 번역 언어로 쓴 글을 선택하면 이 언어로 번역합니다", authMode: "인증 방식", authPlan: "ChatGPT 구독 로그인", planNote: "ChatGPT 요금제 한도를 씁니다. 내용은 OpenAI로 전송됩니다. OpenAI 사정에 따라 로그인이 안 될 수 있습니다.", planUsage: "사용량 관리", planIn: "ChatGPT에 로그인됨", planOut: "로그인하지 않음", planWaiting: "브라우저에서 로그인하세요…", signOut: "로그아웃", keyOnly: "구독 로그인은 외부 앱에 허용되지 않아 API 키만 지원", copyShortcut: "화면 영역 글자 복사",
    autostart: "로그인 시 열기", keySaved: "저장됨. 바꾸려면 새 키 입력", keyEmpty: "키를 입력하고 Return", keyMark: "키 저장됨", keyNeeded: "API 키가 필요합니다",
    sendNote: "선택한 텍스트와 이미지가 {company}로 전송됩니다", reset: "기본값으로",
    addMore: "더 담기", saveCsv: "CSV 저장", saveExcel: "Excel 저장", clearBasket: "비우기", copyAll: "모두 복사", moveUp: "위로", openLink: "링크 열기", copyPassword: "비밀번호 복사", saved: "✓ 저장했습니다", saveFailed: "저장하지 못했습니다", loading: "번역 중…", original: "원문", copy: "복사", copied: "복사됨", appleEngine: "Apple · 기기에서 번역",
    truncated: "결과 일부가 잘렸습니다. 더 적은 분량을 선택하세요.",
    theme: "테마", themeSystem: "시스템 설정에 맞춤", themeLight: "라이트", themeDark: "다크", themePurple: "미드나잇 퍼플", themeMetallic: "메탈릭", themeRoyal: "로열 블루", opacity: "결과 창 불투명도",
    open: "열기…", pack: "언어팩", packReady: "✓ 설치됨", needed: "! 필요", unsupported: "지원 안 함", allowed: "✓ 허용됨",
    permControl: "기기 제어(손쉬운 사용)", permScreen: "화면 및 시스템 오디오 녹음", recording: "키 입력… (Esc 취소)",
    retry: "다시 시도", desc_general: "화면 언어와 모양, 자동 실행을 정합니다.", desc_translate: "번역할 언어와 번역 엔진을 정합니다.", desc_shortcuts: "어느 앱에서나 쓰는 단축키입니다.", desc_permissions: "선택한 글과 화면을 읽는 데 필요한 권한입니다.", welcomeTitle: "시작하기", welcome1: "‘권한’에서 두 항목을 허용하세요. 화면 녹음은 허용한 뒤 앱을 다시 여세요.", welcome2: "Apple 번역에는 언어팩이 필요합니다. ‘번역’에서 확인하세요.", welcome3: "글을 선택하고 ⌥⇧T, 화면 영역 번역은 ⌥⇧I, 글자 복사는 ⌥⇧M입니다.", welcomeDone: "완료", delete: "삭제", deleteConfirm: "한 번 더 눌러 삭제", cancelHint: "Esc로 닫기", restart: "앱 다시 실행", openSystemSettings: "시스템 설정 열기",
    welcome2Ai: "‘번역’에서 API 키를 입력하세요.",
    welcome3Win: "글을 선택하고 Ctrl+Alt+T, 화면 영역 번역은 Ctrl+Alt+I입니다.",
    openSettings: "설정 열기",
  },
  en: {
    groupTranslate: "Translation", groupShortcuts: "Shortcuts", groupPermissions: "Permissions", groupGeneral: "General",
    language: "Translate to", uiLanguage: "Display language", engine: "Translation engine",
    engineApple: "Apple built-in (on device)", engineAi: "AI model", appleNote: "Translates on this Mac, no internet needed",
    model: "Model", apiKey: "API key", textShortcut: "Translate selected text", imageShortcut: "Translate screen area", wider: "Wider", narrower: "Narrower", pageShortcut: "Get page text under pointer", replace: "Replace", summarize: "Summarize", findTasks: "Find tasks", translate: "Translate", working: "The AI is working…", sendLanguage: "Send in", sendHint: "Text you wrote in your own language is translated into this one", authMode: "Authentication", authPlan: "ChatGPT subscription", planNote: "Uses your ChatGPT plan limit. Content is sent to OpenAI. Sign-in may be unavailable for some accounts.", planUsage: "Manage usage", planIn: "Signed in to ChatGPT", planOut: "Not signed in", planWaiting: "Sign in in your browser…", signOut: "Sign out", keyOnly: "API key only: subscription login isn’t allowed for third-party apps", copyShortcut: "Copy text from screen area",
    autostart: "Open at login", keySaved: "Saved. Enter a new key to replace.", keyEmpty: "Enter key, then Return", keyMark: "key saved", keyNeeded: "API key needed",
    sendNote: "Selected text and images are sent to {company}", reset: "Reset to default",
    addMore: "Add More", saveCsv: "Save CSV", saveExcel: "Save Excel", clearBasket: "Clear", copyAll: "Copy All", moveUp: "Move up", openLink: "Open Link", copyPassword: "Copy Password", saved: "✓ Saved", saveFailed: "Could not save", loading: "Translating…", original: "Original", copy: "Copy", copied: "Copied", appleEngine: "Apple · on device",
    truncated: "Part of the result is missing. Select less content.",
    theme: "Theme", themeSystem: "Match system", themeLight: "Light", themeDark: "Dark", themePurple: "Midnight purple", themeMetallic: "Metallic", themeRoyal: "Royal blue", opacity: "Result window opacity",
    open: "Open…", pack: "Languages", packReady: "✓ Installed", needed: "! Needed", unsupported: "Not supported", allowed: "✓ Allowed",
    permControl: "Device control (Accessibility)", permScreen: "Screen & system audio recording", recording: "Type keys… (Esc)",
    retry: "Try Again", desc_general: "Choose the display language, appearance, and login behavior.", desc_translate: "Choose the target language and translation engine.", desc_shortcuts: "Shortcuts that work in any app.", desc_permissions: "Needed to read selected text and the screen.", welcomeTitle: "Get started", welcome1: "Allow both under Permissions. Reopen the app after allowing screen recording.", welcome2: "Apple Translation needs downloaded languages. Check under Translation.", welcome3: "Select text and press ⌥⇧T, press ⌥⇧I to translate a screen area, or ⌥⇧M to copy its text.", welcomeDone: "Done", delete: "Delete", deleteConfirm: "Click again to delete", cancelHint: "Esc to close", restart: "Restart App", openSystemSettings: "Open System Settings",
    welcome2Ai: "Enter an API key under Translation.",
    welcome3Win: "Select text and press Ctrl+Alt+T, or press Ctrl+Alt+I to translate a screen area.",
    openSettings: "Open Settings",
  },
  vi: {
    groupTranslate: "Dịch", groupShortcuts: "Phím tắt", groupPermissions: "Quyền", groupGeneral: "Cài đặt chung",
    language: "Dịch sang", uiLanguage: "Ngôn ngữ hiển thị", engine: "Công cụ dịch",
    engineApple: "Apple tích hợp (trên máy)", engineAi: "Mô hình AI", appleNote: "Dịch ngay trên máy, không cần internet",
    model: "Mô hình", apiKey: "Khóa API", textShortcut: "Dịch văn bản đã chọn", imageShortcut: "Dịch vùng màn hình", wider: "Rộng hơn", narrower: "Hẹp hơn", pageShortcut: "Lấy nội dung dưới con trỏ", replace: "Thay thế", summarize: "Tóm tắt", findTasks: "Việc cần làm", translate: "Dịch", working: "AI đang xử lý…", sendLanguage: "Ngôn ngữ gửi đi", sendHint: "Văn bản viết bằng ngôn ngữ của bạn được dịch sang ngôn ngữ này", authMode: "Xác thực", authPlan: "Gói ChatGPT", planNote: "Dùng hạn mức gói ChatGPT. Nội dung được gửi đến OpenAI. Một số tài khoản có thể không đăng nhập được.", planUsage: "Quản lý mức dùng", planIn: "Đã đăng nhập ChatGPT", planOut: "Chưa đăng nhập", planWaiting: "Hãy đăng nhập trong trình duyệt…", signOut: "Đăng xuất", keyOnly: "Chỉ dùng khóa API: ứng dụng ngoài không được dùng đăng nhập gói", copyShortcut: "Sao chép chữ từ vùng màn hình",
    autostart: "Mở khi đăng nhập", keySaved: "Đã lưu. Nhập khóa mới để thay.", keyEmpty: "Nhập khóa rồi nhấn Return", keyMark: "đã lưu khóa", keyNeeded: "Cần khóa API",
    sendNote: "Văn bản và hình ảnh đã chọn được gửi đến {company}", reset: "Về mặc định",
    addMore: "Gom thêm", saveCsv: "Lưu CSV", saveExcel: "Lưu Excel", clearBasket: "Xóa hết", copyAll: "Sao chép tất cả", moveUp: "Lên trên", openLink: "Mở liên kết", copyPassword: "Sao chép mật khẩu", saved: "✓ Đã lưu", saveFailed: "Không lưu được", loading: "Đang dịch…", original: "Bản gốc", copy: "Sao chép", copied: "Đã sao chép", appleEngine: "Apple · trên máy",
    truncated: "Kết quả bị thiếu một phần. Hãy chọn ít nội dung hơn.",
    theme: "Giao diện", themeSystem: "Theo hệ thống", themeLight: "Sáng", themeDark: "Tối", themePurple: "Tím đêm", themeMetallic: "Ánh kim", themeRoyal: "Xanh hoàng gia", opacity: "Độ đậm cửa sổ kết quả",
    open: "Mở…", pack: "Gói ngôn ngữ", packReady: "✓ Đã cài", needed: "! Cần cấp", unsupported: "Không hỗ trợ", allowed: "✓ Đã cho phép",
    permControl: "Điều khiển thiết bị (Trợ năng)", permScreen: "Bản ghi âm thanh hệ thống & màn hình", recording: "Nhấn phím… (Esc)",
    retry: "Thử lại", desc_general: "Chọn ngôn ngữ hiển thị, giao diện và khởi động cùng máy.", desc_translate: "Chọn ngôn ngữ đích và công cụ dịch.", desc_shortcuts: "Phím tắt dùng được trong mọi ứng dụng.", desc_permissions: "Cần để đọc văn bản đã chọn và màn hình.", welcomeTitle: "Bắt đầu", welcome1: "Cho phép cả hai mục trong Quyền. Mở lại ứng dụng sau khi cho phép ghi màn hình.", welcome2: "Dịch của Apple cần gói ngôn ngữ. Kiểm tra ở phần Dịch.", welcome3: "Chọn văn bản rồi nhấn ⌥⇧T, ⌥⇧I để dịch vùng màn hình, hoặc ⌥⇧M để sao chép chữ.", welcomeDone: "Xong", delete: "Xóa", deleteConfirm: "Nhấn lần nữa để xóa", cancelHint: "Esc để đóng", restart: "Mở lại ứng dụng", openSystemSettings: "Mở Cài đặt hệ thống",
    welcome2Ai: "Nhập khóa API trong phần Dịch.",
    welcome3Win: "Chọn văn bản rồi nhấn Ctrl+Alt+T, hoặc Ctrl+Alt+I để dịch vùng màn hình.",
    openSettings: "Mở Cài đặt",
  },
};

let uiLanguage = "ko";
const t = (key) => STRINGS[uiLanguage][key];

function applyTheme(theme) {
  document.documentElement.dataset.theme = theme;
}

function applyLanguage(code) {
  uiLanguage = STRINGS[code] ? code : "en";
  document.documentElement.lang = uiLanguage;
  for (const element of document.querySelectorAll("[data-i18n]")) element.textContent = t(element.dataset.i18n);
}
