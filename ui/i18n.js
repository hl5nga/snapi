// 화면 문구. HTML 의 data-i18n 값이 여기의 키다.
const STRINGS = {
  ko: {
    groupVoice: "음성 입력", voiceLimit: "최대 입력할 수 있는 음성의 길이는 2분입니다. 1분 50초에 알려 주고, 2분이 되면 자동으로 받아써 입력합니다.", voiceEnglish: "외국어 원어 표시", voiceEnglishHint: "“버튼”을 “button”처럼 씁니다. 지금은 한국어로 말할 때의 영어 단어만 됩니다.", voiceSound: "효과음", voiceSoundHint: "녹음 시작, 입력 완료, 시간 임박을 소리로 알립니다", voiceTidy: "음성 문장 다듬기", tidyOff: "사용 안 함", tidyGemini: "AI(Gemini) 다듬기",
    voiceShortcut: "음성 입력", voiceKeys: "누르면 시작·끝, 길게 누르면 떼는 순간 끝. Esc 취소. Fn일 때는 ⌥⇧V도 됩니다. Fn이 다른 동작을 하면 키보드 설정의 🌐 키를 ‘아무것도 안 함’으로 바꾸세요 “전 꺼”, “전전 꺼”, “전전전 꺼”라고 말하면 앞서 받아쓴 글을 다시 넣고, “목록”이라고 말하면 최근 5개를 보여줍니다. 한 번에 2분까지 말할 수 있습니다. 듣는 중에 T를 누르면 번역창이 열립니다.", voiceLanguage: "음성 입력에서 말하는 언어",
    voiceOff: "다듬지 않고 넣습니다. 이 Mac 안에서만 처리합니다", voiceOn: "받아쓴 글을 Google에 보내 다듬습니다. 음성은 보내지 않습니다", voiceNeedsKey: "! Gemini API 키가 필요합니다. 번역 > AI 모델 > Gemini에서 저장하세요",
    refineShortcut: "선택한 글 다듬기", refineWhere: "형식을 고르면 이 글을 {engine}에 보내 다듬습니다", refineHere: "형식을 고르면 이 Mac에서 다듬습니다", refineNoAi: "다듬으려면 AI 모델이 필요합니다",
    refine: "AI로 다듬기", refining: "다듬는 중: {style}…", refinedWith: "✓ {style} · {engine}", myStyles: "내 형식", groupStyles: "다듬기", style_polite: "정중하게", style_formal: "공식적으로", style_plain: "쉬운 일상 표현", style_friend: "친구끼리", style_modern: "모던하고 고급스럽게", builtInStyles: "기본 형식", stylesHint: "번역 결과의 ‘AI로 다듬기’와 ‘선택한 글 다듬기’ 단축키에서 고를 형식입니다. 형식을 고르면 글과 형식 설명이 결과 창에 표시된 AI로 전송됩니다. 설명을 비워 두면 이름대로 다듬습니다.", addStyle: "형식 추가", styleNameHint: "이름 (예: 광고 문구)", styleHowHint: "설명 (예: 짧고 눈에 띄게, 느낌표 없이)",
    groupGlossary: "용어집", checkUpdates: "새 버전 자동 확인", checkHint: "하루에 한 번 GitHub에서 버전만 확인합니다", checkNow: "업데이트 확인", checking: "확인 중…", upToDate: "최신 버전입니다", checkFailed: "확인하지 못했습니다. 인터넷 연결을 확인하세요", updateFound: "새 버전 {version}이 있습니다", download: "다운로드…", windowWidth: "창 폭", width_normal: "기본", width_wide: "넓게", width_extra: "아주 넓게", windowWider: "창 넓게", windowNarrower: "창 좁게", windowNormal: "창 기본 폭", speak: "듣기", stop: "멈춤", noVoice: "이 언어의 음성이 없습니다", onDevice: "기기에서 처리", chooseEngine: "AI 선택", taskEngine: "요약·할 일에 쓸 AI", copyTable: "표로 복사", saveCalendar: "캘린더 파일 저장", noDue: "기한이 있는 할 일을 고르세요", noTodos: "할 일을 찾지 못했습니다", listenExtra: "아래 칸 듣기", localModel: "기기 내 요약·할 일", localHint: "Apple Intelligence가 준비되면 키 없이 이 Mac에서 처리합니다", modelReady: "✓ 준비됨", modelOff: "Apple Intelligence 꺼짐", modelPreparing: "macOS가 모델을 준비하는 중", desc_glossary: "늘 같은 말로 옮길 용어입니다.", glossaryHint: "이름, 제품명, 회사 용어를 늘 같은 말로 옮깁니다. AI 모델에만 적용되고 Apple 번역에는 적용되지 않습니다. 글에 나온 용어는 글과 함께 그 AI로 전송됩니다.", addTerm: "용어 추가", termFrom: "원문 용어", termTo: "번역 용어", allLanguages: "모든 언어",
    groupTranslate: "번역", groupShortcuts: "단축키", groupPermissions: "권한", groupGeneral: "일반",
    language: "번역 언어", uiLanguage: "화면 언어", engine: "번역 엔진",
    engineApple: "Apple 내장 (기기에서)", engineAi: "AI 모델", appleNote: "인터넷 없이 이 Mac에서 번역합니다",
    model: "모델", apiKey: "API 키", textShortcut: "선택한 텍스트 번역", imageShortcut: "화면 영역 번역", wider: "넓게", narrower: "좁게", pageShortcut: "마우스 아래 본문 가져오기", replace: "교체하기", summarize: "결과 요약", findTasks: "할 일 뽑기", translate: "번역", working: "AI가 정리하는 중…", sendLanguage: "보낼 언어", sendHint: "내 번역 언어로 쓴 글을 선택하면 이 언어로 번역합니다", authMode: "인증 방식", authPlan: "ChatGPT 구독 로그인", planNote: "ChatGPT 요금제 한도를 씁니다. 내용은 OpenAI로 전송됩니다. OpenAI 사정에 따라 로그인이 안 될 수 있습니다.", planUsage: "사용량 관리", planIn: "ChatGPT에 로그인됨", planOut: "로그인하지 않음", planWaiting: "브라우저에서 로그인하세요…", signOut: "로그아웃", keyOnly: "구독 로그인은 외부 앱에 허용되지 않아 API 키만 지원", copyShortcut: "화면 영역 글자 복사",
    autostart: "로그인 시 열기", keySaved: "저장됨. 바꾸려면 새 키 입력", keyEmpty: "키를 입력하고 Return", keyMark: "키 저장됨", keyNeeded: "API 키가 필요합니다",
    sendNote: "선택한 글과 화면에서 읽은 글자가 {company}로 전송됩니다. 화면 이미지는 ‘이미지로’ 버튼을 누를 때만 보냅니다", sendNoteWin: "선택한 텍스트와 이미지가 {company}로 전송됩니다", reset: "기본값으로",
    tone: "말투", defaultTone: "기본 말투", toneNone: "기본", toneHint: "AI 번역에 적용합니다. 결과 창에서 바꿀 수 있습니다", toneApple: "번역 엔진이 AI 모델일 때 바꿀 수 있습니다", toneDefault: "기본 말투", tonePolite: "정중하게", toneCasual: "친근하게", toneFriend: "친구에게 (반말)", useImage: "이미지로 다시", sendImage: "이미지로 보내기", recent: "최근 번역", older: "이전 번역", newer: "다음 번역", withEngine: "{engine}로 번역",
    addMore: "더 담기", saveCsv: "CSV 저장", saveExcel: "Excel 저장", clearBasket: "비우기", copyAll: "모두 복사", moveUp: "위로", openLink: "링크 열기", copyPassword: "비밀번호 복사", saved: "✓ 저장했습니다", saveFailed: "저장하지 못했습니다", keyClose: "닫기", keyGuide: "단축키 안내", guideResult: "번역 결과", guideCopy: "글자 복사·담기", guideOther: "본문·오류·공통", guideExtra: "아래 칸 복사", guideNote: "결과 창이 선택된 상태에서 동작합니다. 글자 복사 알림은 창을 한 번 클릭한 뒤 누르세요.", loading: "번역 중…", original: "원문", copy: "복사", copied: "복사됨", appleEngine: "Apple · 기기에서 번역",
    truncated: "결과 일부가 잘렸습니다. 더 적은 분량을 선택하세요.",
    theme: "테마", themeSystem: "시스템 설정에 맞춤", themeLight: "라이트", themeDark: "다크", themePurple: "미드나잇 퍼플", themeMetallic: "메탈릭", themeRoyal: "로열 블루", opacity: "결과 창 불투명도",
    open: "열기…", pack: "언어팩", packReady: "✓ 설치됨", needed: "! 필요", unsupported: "지원 안 함", allowed: "✓ 허용됨",
    permControl: "기기 제어(손쉬운 사용)", permScreen: "화면 및 시스템 오디오 녹음", recording: "키 입력… (Esc 취소)",
    retry: "다시 시도", desc_general: "화면 언어와 모양, 자동 실행을 정합니다.", desc_translate: "번역할 언어와 번역 엔진을 정합니다.", desc_shortcuts: "어느 앱에서나 쓰는 단축키입니다.", desc_permissions: "선택한 글과 화면을 읽는 데 필요한 권한입니다.", welcomeTitle: "시작하기", welcome1: "‘권한’에서 두 항목을 허용하세요. 화면 녹음은 허용한 뒤 앱을 다시 여세요.", welcome2: "Apple 번역에는 언어팩이 필요합니다. ‘번역’에서 확인하세요.", welcome3: "글을 선택하고 ⌥⇧T, 화면 영역 번역은 ⌥⇧I, 글자 복사는 ⌥⇧M입니다.", welcomeDone: "완료", delete: "삭제", deleteConfirm: "한 번 더 눌러 삭제", cancelHint: "Esc로 닫기", restart: "앱 다시 실행", openSystemSettings: "시스템 설정 열기",
    welcome2Ai: "‘번역’에서 API 키를 입력하세요.",
    welcome3Win: "글을 선택하고 Ctrl+Alt+T, 화면 영역 번역은 Ctrl+Alt+I, 글자 복사는 Ctrl+Alt+M입니다.",
    openSettings: "설정 열기",
  },
  en: {
    groupVoice: "Voice Input", voiceLimit: "The longest you can speak at once is 2 minutes. You are warned at 1:50, and at 2:00 it is typed automatically.", voiceEnglish: "Foreign words in original spelling", voiceEnglishHint: "Writes “버튼” as “button”. For now only English words in Korean speech.", voiceSound: "Sound effects", voiceSoundHint: "Sounds when recording starts, text is typed and time is running out", voiceTidy: "Tidy dictated text", tidyOff: "Off", tidyGemini: "AI (Gemini)",
    voiceShortcut: "Voice input", voiceKeys: "Press to start and stop, or hold and release. Esc cancels. With Fn, ⌥⇧V works too. If Fn does something else, set the 🌐 key to “Do Nothing” in Keyboard settings Say “previous” to type the last dictation again, or “history” to pick from the last five. Up to two minutes at a time. Press T while listening to open the translation instead.", voiceLanguage: "Spoken language for voice input",
    voiceOff: "Not tidied, processed only on this Mac", voiceOn: "The transcript is sent to Google to be tidied. Audio is never sent", voiceNeedsKey: "! A Gemini API key is needed. Save one under Translation > AI model > Gemini",
    refineShortcut: "Refine selected text", refineWhere: "Choose a style to send this text to {engine} and refine it", refineHere: "Choose a style to refine this text on this Mac", refineNoAi: "Refining needs an AI model",
    refine: "Refine with AI", refining: "Refining: {style}…", refinedWith: "✓ {style} · {engine}", myStyles: "My styles", groupStyles: "Refine", style_polite: "Polite", style_formal: "Formal", style_plain: "Plain everyday words", style_friend: "Between friends", style_modern: "Modern and refined", builtInStyles: "Built-in styles", stylesHint: "Styles you can choose under “Refine with AI” in a translation or with the Refine selected text shortcut. When you choose one, the text and the style description are sent to the AI named in the result window. With no description, the name is used.", addStyle: "Add Style", styleNameHint: "Name (e.g. Ad copy)", styleHowHint: "Description (e.g. short and catchy, no exclamation marks)",
    groupGlossary: "Glossary", checkUpdates: "Check for new versions", checkHint: "Checks only the version on GitHub, once a day", checkNow: "Check for Updates", checking: "Checking…", upToDate: "You have the latest version", checkFailed: "Couldn’t check. Check your internet connection", updateFound: "Version {version} is available", download: "Download…", windowWidth: "Window width", width_normal: "Normal", width_wide: "Wider", width_extra: "Extra wider", windowWider: "Wider window", windowNarrower: "Narrower window", windowNormal: "Normal window width", speak: "Listen", stop: "Stop", noVoice: "No voice for this language", onDevice: "On device", chooseEngine: "Choose AI", taskEngine: "AI for summaries and tasks", copyTable: "Copy as Table", saveCalendar: "Save Calendar File", noDue: "Select a task with a due date", noTodos: "No tasks found", listenExtra: "Listen to lower pane", localModel: "On-device summaries and tasks", localHint: "Runs on this Mac without a key once Apple Intelligence is ready", modelReady: "✓ Ready", modelOff: "Apple Intelligence is off", modelPreparing: "macOS is preparing the model", desc_glossary: "Terms that are always translated the same way.", glossaryHint: "Names, products and company terms are always translated the same way. Applies to AI models, not Apple Translation. Terms found in your text are sent to that AI with it.", addTerm: "Add Term", termFrom: "Original term", termTo: "Translation", allLanguages: "All languages",
    groupTranslate: "Translation", groupShortcuts: "Shortcuts", groupPermissions: "Permissions", groupGeneral: "General",
    language: "Translate to", uiLanguage: "Display language", engine: "Translation engine",
    engineApple: "Apple built-in (on device)", engineAi: "AI model", appleNote: "Translates on this Mac, no internet needed",
    model: "Model", apiKey: "API key", textShortcut: "Translate selected text", imageShortcut: "Translate screen area", wider: "Wider", narrower: "Narrower", pageShortcut: "Get page text under pointer", replace: "Replace", summarize: "Summarize", findTasks: "Find tasks", translate: "Translate", working: "The AI is working…", sendLanguage: "Send in", sendHint: "Text you wrote in your own language is translated into this one", authMode: "Authentication", authPlan: "ChatGPT subscription", planNote: "Uses your ChatGPT plan limit. Content is sent to OpenAI. Sign-in may be unavailable for some accounts.", planUsage: "Manage usage", planIn: "Signed in to ChatGPT", planOut: "Not signed in", planWaiting: "Sign in in your browser…", signOut: "Sign out", keyOnly: "API key only: subscription login isn’t allowed for third-party apps", copyShortcut: "Copy text from screen area",
    autostart: "Open at login", keySaved: "Saved. Enter a new key to replace.", keyEmpty: "Enter key, then Return", keyMark: "key saved", keyNeeded: "API key needed",
    sendNote: "Selected text and text read from the screen are sent to {company}. Screen images are sent only when you click an image button", sendNoteWin: "Selected text and images are sent to {company}", reset: "Reset to default",
    tone: "Tone", defaultTone: "Default tone", toneNone: "Default", toneHint: "Used for AI translation. You can change it in the result window", toneApple: "Available when the engine is AI model", toneDefault: "Default tone", tonePolite: "Polite", toneCasual: "Casual", toneFriend: "To a friend", useImage: "Retry with Image", sendImage: "Send Image", recent: "Recent Translation", older: "Previous translation", newer: "Next translation", withEngine: "Use {engine}",
    addMore: "Add More", saveCsv: "Save CSV", saveExcel: "Save Excel", clearBasket: "Clear", copyAll: "Copy All", moveUp: "Move up", openLink: "Open Link", copyPassword: "Copy Password", saved: "✓ Saved", saveFailed: "Could not save", keyClose: "Close", keyGuide: "Shortcuts", guideResult: "Translation result", guideCopy: "Copied text and collection", guideOther: "Page text, errors and general", guideExtra: "Copy lower pane", guideNote: "These work while the result window is active. For a copy notice, click the window first.", loading: "Translating…", original: "Original", copy: "Copy", copied: "Copied", appleEngine: "Apple · on device",
    truncated: "Part of the result is missing. Select less content.",
    theme: "Theme", themeSystem: "Match system", themeLight: "Light", themeDark: "Dark", themePurple: "Midnight purple", themeMetallic: "Metallic", themeRoyal: "Royal blue", opacity: "Result window opacity",
    open: "Open…", pack: "Languages", packReady: "✓ Installed", needed: "! Needed", unsupported: "Not supported", allowed: "✓ Allowed",
    permControl: "Device control (Accessibility)", permScreen: "Screen & system audio recording", recording: "Type keys… (Esc)",
    retry: "Try Again", desc_general: "Choose the display language, appearance, and login behavior.", desc_translate: "Choose the target language and translation engine.", desc_shortcuts: "Shortcuts that work in any app.", desc_permissions: "Needed to read selected text and the screen.", welcomeTitle: "Get started", welcome1: "Allow both under Permissions. Reopen the app after allowing screen recording.", welcome2: "Apple Translation needs downloaded languages. Check under Translation.", welcome3: "Select text and press ⌥⇧T, press ⌥⇧I to translate a screen area, or ⌥⇧M to copy its text.", welcomeDone: "Done", delete: "Delete", deleteConfirm: "Click again to delete", cancelHint: "Esc to close", restart: "Restart App", openSystemSettings: "Open System Settings",
    welcome2Ai: "Enter an API key under Translation.",
    welcome3Win: "Select text and press Ctrl+Alt+T, press Ctrl+Alt+I to translate a screen area, or Ctrl+Alt+M to copy its text.",
    openSettings: "Open Settings",
  },
  vi: {
    groupVoice: "Nhập giọng nói", voiceLimit: "Thời lượng nói tối đa mỗi lần là 2 phút. Sẽ có cảnh báo ở 1:50 và tự động nhập khi đủ 2 phút.", voiceEnglish: "Từ nước ngoài theo nguyên ngữ", voiceEnglishHint: "Viết “버튼” thành “button”. Hiện chỉ áp dụng cho từ tiếng Anh khi nói tiếng Hàn.", voiceSound: "Âm thanh", voiceSoundHint: "Báo khi bắt đầu ghi, khi nhập xong và khi sắp hết giờ", voiceTidy: "Chỉnh câu đã nói", tidyOff: "Không dùng", tidyGemini: "AI (Gemini)",
    voiceShortcut: "Nhập bằng giọng nói", voiceKeys: "Nhấn để bắt đầu và kết thúc, hoặc giữ rồi thả. Esc để hủy. Khi dùng Fn, ⌥⇧V cũng được. Nếu Fn làm việc khác, đặt phím 🌐 thành “Không làm gì” trong cài đặt Bàn phím Nói “câu trước” để nhập lại, hoặc “lịch sử” để chọn trong 5 câu gần nhất. Mỗi lần nói tối đa 2 phút. Nhấn T khi đang nghe để mở bản dịch.", voiceLanguage: "Ngôn ngữ nói khi nhập bằng giọng",
    voiceOff: "Không chỉnh câu, chỉ xử lý trên máy này", voiceOn: "Bản chép lời được gửi đến Google để chỉnh sửa. Âm thanh không được gửi", voiceNeedsKey: "! Cần khóa API Gemini. Lưu tại Dịch > Mô hình AI > Gemini",
    refineShortcut: "Trau chuốt văn bản đã chọn", refineWhere: "Chọn kiểu để gửi văn bản này đến {engine} và trau chuốt", refineHere: "Chọn kiểu để trau chuốt ngay trên máy Mac này", refineNoAi: "Cần mô hình AI để trau chuốt",
    refine: "Trau chuốt bằng AI", refining: "Đang trau chuốt: {style}…", refinedWith: "✓ {style} · {engine}", myStyles: "Kiểu của tôi", groupStyles: "Trau chuốt", style_polite: "Lịch sự", style_formal: "Trang trọng", style_plain: "Từ ngữ đời thường", style_friend: "Giữa bạn bè", style_modern: "Hiện đại và tinh tế", builtInStyles: "Kiểu có sẵn", stylesHint: "Các kiểu có thể chọn ở “Trau chuốt bằng AI” trong bản dịch hoặc bằng phím tắt trau chuốt văn bản đã chọn. Khi bạn chọn, văn bản và mô tả kiểu được gửi đến AI ghi trong cửa sổ kết quả. Nếu để trống mô tả, tên kiểu sẽ được dùng.", addStyle: "Thêm kiểu", styleNameHint: "Tên (ví dụ: Quảng cáo)", styleHowHint: "Mô tả (ví dụ: ngắn gọn, nổi bật, không dùng dấu chấm than)",
    groupGlossary: "Thuật ngữ", checkUpdates: "Tự động kiểm tra phiên bản mới", checkHint: "Mỗi ngày một lần, chỉ kiểm tra số phiên bản trên GitHub", checkNow: "Kiểm tra cập nhật", checking: "Đang kiểm tra…", upToDate: "Bạn đang dùng phiên bản mới nhất", checkFailed: "Không kiểm tra được. Hãy kiểm tra kết nối internet", updateFound: "Đã có phiên bản {version}", download: "Tải xuống…", windowWidth: "Độ rộng cửa sổ", width_normal: "Bình thường", width_wide: "Rộng", width_extra: "Rất rộng", windowWider: "Cửa sổ rộng hơn", windowNarrower: "Cửa sổ hẹp hơn", windowNormal: "Độ rộng bình thường", speak: "Nghe", stop: "Dừng", noVoice: "Không có giọng đọc cho ngôn ngữ này", onDevice: "Trên máy", chooseEngine: "Chọn AI", taskEngine: "AI để tóm tắt và tìm việc", copyTable: "Sao chép dạng bảng", saveCalendar: "Lưu tệp lịch", noDue: "Hãy chọn việc có hạn", noTodos: "Không tìm thấy việc cần làm", listenExtra: "Nghe ô bên dưới", localModel: "Tóm tắt và tìm việc trên máy", localHint: "Chạy trên máy Mac này mà không cần khóa khi Apple Intelligence sẵn sàng", modelReady: "✓ Sẵn sàng", modelOff: "Apple Intelligence đang tắt", modelPreparing: "macOS đang chuẩn bị mô hình", desc_glossary: "Các thuật ngữ luôn được dịch giống nhau.", glossaryHint: "Tên riêng, sản phẩm và thuật ngữ công ty luôn được dịch giống nhau. Áp dụng cho mô hình AI, không áp dụng cho Apple. Thuật ngữ có trong văn bản được gửi đến AI đó cùng văn bản.", addTerm: "Thêm thuật ngữ", termFrom: "Từ gốc", termTo: "Bản dịch", allLanguages: "Mọi ngôn ngữ",
    groupTranslate: "Dịch", groupShortcuts: "Phím tắt", groupPermissions: "Quyền", groupGeneral: "Cài đặt chung",
    language: "Dịch sang", uiLanguage: "Ngôn ngữ hiển thị", engine: "Công cụ dịch",
    engineApple: "Apple tích hợp (trên máy)", engineAi: "Mô hình AI", appleNote: "Dịch ngay trên máy, không cần internet",
    model: "Mô hình", apiKey: "Khóa API", textShortcut: "Dịch văn bản đã chọn", imageShortcut: "Dịch vùng màn hình", wider: "Rộng hơn", narrower: "Hẹp hơn", pageShortcut: "Lấy nội dung dưới con trỏ", replace: "Thay thế", summarize: "Tóm tắt", findTasks: "Việc cần làm", translate: "Dịch", working: "AI đang xử lý…", sendLanguage: "Ngôn ngữ gửi đi", sendHint: "Văn bản viết bằng ngôn ngữ của bạn được dịch sang ngôn ngữ này", authMode: "Xác thực", authPlan: "Gói ChatGPT", planNote: "Dùng hạn mức gói ChatGPT. Nội dung được gửi đến OpenAI. Một số tài khoản có thể không đăng nhập được.", planUsage: "Quản lý mức dùng", planIn: "Đã đăng nhập ChatGPT", planOut: "Chưa đăng nhập", planWaiting: "Hãy đăng nhập trong trình duyệt…", signOut: "Đăng xuất", keyOnly: "Chỉ dùng khóa API: ứng dụng ngoài không được dùng đăng nhập gói", copyShortcut: "Sao chép chữ từ vùng màn hình",
    autostart: "Mở khi đăng nhập", keySaved: "Đã lưu. Nhập khóa mới để thay.", keyEmpty: "Nhập khóa rồi nhấn Return", keyMark: "đã lưu khóa", keyNeeded: "Cần khóa API",
    sendNote: "Văn bản đã chọn và chữ đọc từ màn hình được gửi đến {company}. Ảnh màn hình chỉ được gửi khi bạn nhấn nút dùng ảnh", sendNoteWin: "Văn bản và hình ảnh đã chọn được gửi đến {company}", reset: "Về mặc định",
    tone: "Giọng văn", defaultTone: "Giọng văn mặc định", toneNone: "Mặc định", toneHint: "Áp dụng cho bản dịch AI. Có thể đổi trong cửa sổ kết quả", toneApple: "Chỉ đổi được khi công cụ dịch là Mô hình AI", toneDefault: "Giọng mặc định", tonePolite: "Lịch sự", toneCasual: "Thân mật", toneFriend: "Với bạn bè", useImage: "Thử lại bằng ảnh", sendImage: "Gửi ảnh", recent: "Bản dịch gần đây", older: "Bản dịch trước", newer: "Bản dịch sau", withEngine: "Dùng {engine}",
    addMore: "Gom thêm", saveCsv: "Lưu CSV", saveExcel: "Lưu Excel", clearBasket: "Xóa hết", copyAll: "Sao chép tất cả", moveUp: "Lên trên", openLink: "Mở liên kết", copyPassword: "Sao chép mật khẩu", saved: "✓ Đã lưu", saveFailed: "Không lưu được", keyClose: "Đóng", keyGuide: "Phím tắt", guideResult: "Kết quả dịch", guideCopy: "Chữ đã sao chép và danh sách", guideOther: "Nội dung trang, lỗi và chung", guideExtra: "Sao chép ô bên dưới", guideNote: "Dùng được khi cửa sổ kết quả đang được chọn. Với thông báo sao chép, hãy nhấp vào cửa sổ trước.", loading: "Đang dịch…", original: "Bản gốc", copy: "Sao chép", copied: "Đã sao chép", appleEngine: "Apple · trên máy",
    truncated: "Kết quả bị thiếu một phần. Hãy chọn ít nội dung hơn.",
    theme: "Giao diện", themeSystem: "Theo hệ thống", themeLight: "Sáng", themeDark: "Tối", themePurple: "Tím đêm", themeMetallic: "Ánh kim", themeRoyal: "Xanh hoàng gia", opacity: "Độ đậm cửa sổ kết quả",
    open: "Mở…", pack: "Gói ngôn ngữ", packReady: "✓ Đã cài", needed: "! Cần cấp", unsupported: "Không hỗ trợ", allowed: "✓ Đã cho phép",
    permControl: "Điều khiển thiết bị (Trợ năng)", permScreen: "Bản ghi âm thanh hệ thống & màn hình", recording: "Nhấn phím… (Esc)",
    retry: "Thử lại", desc_general: "Chọn ngôn ngữ hiển thị, giao diện và khởi động cùng máy.", desc_translate: "Chọn ngôn ngữ đích và công cụ dịch.", desc_shortcuts: "Phím tắt dùng được trong mọi ứng dụng.", desc_permissions: "Cần để đọc văn bản đã chọn và màn hình.", welcomeTitle: "Bắt đầu", welcome1: "Cho phép cả hai mục trong Quyền. Mở lại ứng dụng sau khi cho phép ghi màn hình.", welcome2: "Dịch của Apple cần gói ngôn ngữ. Kiểm tra ở phần Dịch.", welcome3: "Chọn văn bản rồi nhấn ⌥⇧T, ⌥⇧I để dịch vùng màn hình, hoặc ⌥⇧M để sao chép chữ.", welcomeDone: "Xong", delete: "Xóa", deleteConfirm: "Nhấn lần nữa để xóa", cancelHint: "Esc để đóng", restart: "Mở lại ứng dụng", openSystemSettings: "Mở Cài đặt hệ thống",
    welcome2Ai: "Nhập khóa API trong phần Dịch.",
    welcome3Win: "Chọn văn bản rồi nhấn Ctrl+Alt+T, Ctrl+Alt+I để dịch vùng màn hình, hoặc Ctrl+Alt+M để sao chép chữ.",
    openSettings: "Mở Cài đặt",
  },
};

// 기본 다듬기 형식. 지시문은 translator.rs 의 style_rule 에 있다.
const STYLES = ["polite", "formal", "plain", "friend", "modern"];

let uiLanguage = "ko";
const t = (key) => STRINGS[uiLanguage][key];

function applyTheme(theme) {
  document.documentElement.dataset.theme = theme;
}

function applyLanguage(code) {
  uiLanguage = STRINGS[code] ? code : "en";
  document.documentElement.lang = uiLanguage;
  for (const element of document.querySelectorAll("[data-i18n]")) element.textContent = t(element.dataset.i18n);
  for (const element of document.querySelectorAll("[data-i18n-label]")) {
    element.setAttribute("aria-label", t(element.dataset.i18nLabel));
    element.title = t(element.dataset.i18nLabel);
  }
}

// 결과 창 단축키. 창의 안내와 설정의 단축키 화면이 같이 쓴다. [키, 문구, ⌘ 없이 누르는지]
const GUIDE = [
  ["guideResult", [["KeyC", "copy"], ["Enter", "replace"], ["Digit1", "summarize"], ["Digit2", "findTasks"], ["Digit3", "refine"], ["shift+KeyC", "guideExtra"], ["KeyP", "speak"], ["shift+KeyP", "listenExtra"], ["KeyO", "original"], ["KeyE", "engine"], ["KeyL", "language"], ["KeyI", "useImage"], ["BracketLeft", "older"], ["BracketRight", "newer"]]],
  ["guideCopy", [["KeyC", "copy"], ["Digit3", "translate"], ["KeyN", "addMore"], ["KeyS", "saveExcel"], ["shift+KeyS", "saveCsv"], ["Backspace", "clearBasket"]]],
  ["guideOther", [["BracketRight", "wider"], ["BracketLeft", "narrower"], ["Equal", "windowWider"], ["Minus", "windowNarrower"], ["Digit0", "windowNormal"], ["KeyR", "retry"], ["Comma", "openSettings"], ["Slash", "keyGuide"], ["Esc", "keyClose", true]]],
];

const KEY_NAMES = { Equal: ["+", "+"], Minus: ["-", "-"], Enter: ["↩", "Enter"], Backspace: ["⌫", "Backspace"], Comma: [",", ","], Slash: ["/", "/"], BracketLeft: ["[", "["], BracketRight: ["]", "]"] };

function keyLabel(spec, mac) {
  const parts = spec.split("+");
  const code = parts.pop();
  const key = KEY_NAMES[code]?.[mac ? 0 : 1] ?? code.replace(/^(Key|Digit)/, "");
  const shift = parts.includes("shift");
  return mac ? `${shift ? "⇧" : ""}⌘${key}` : `Ctrl+${shift ? "Shift+" : ""}${key}`;
}

function guideNodes(mac) {
  const element = (tag, text) => Object.assign(document.createElement(tag), { textContent: text });
  return GUIDE.map(([title, rows]) => {
    const group = document.createElement("section");
    const list = document.createElement("dl");
    for (const [spec, name, bare] of rows) {
      if (!mac && name === "useImage") continue; // Windows 는 처음부터 이미지를 보낸다
      list.append(element("dt", t(name)), element("dd", bare ? spec : keyLabel(spec, mac)));
    }
    group.append(element("h4", t(title)), list);
    return group;
  });
}
