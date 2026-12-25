# snapi

macOS 메뉴 막대 번역 앱. Rust + Tauri 2, 화면은 번들러 없는 정적 HTML/JS.

## 기능
- `⌥⇧T` : 다른 앱에서 드래그해 둔 텍스트를 번역 (손쉬운 사용 권한)
- `⌥⇧Y` : 선택한 글을 번역 없이 같은 언어로 다듬는다 (손쉬운 사용 권한). 형식 버튼(`⌘1`~`⌘9`)을 누를 때만 AI 로 보내고, 늘 처음 글에서 다듬는다
- `⌥⇧I` : 영역을 드래그해 번역 (화면 기록 권한). 글자는 기기에서 읽고 AI 엔진에는 읽은 글만 보낸다. 이미지는 사용자가 "이미지로 다시"를 누를 때만 보낸다(Windows 는 번역할 때 이미지를 보낸다)
- `⌥⇧M` : 영역의 글자를 클립보드에 복사 (화면 기록 권한). 표는 HTML + 탭 구분으로 넣어 스프레드시트에서 칸이 나뉜다. 기기 안에서만 처리하며 표 인식은 macOS 26+
- `⌥⇧H` : 마우스 아래 웹 페이지의 본문 글만 가져온다 (접근성 API). 글을 선택해 두면 거기서부터 본문 끝까지. 넓게/좁게로 범위를 바꾼다. 마우스가 표 위면 화면 밖의 행까지 표 전체를 가져오고(표처럼 꾸민 목록은 글자 위치로), CSV/Excel 로 저장할 수 있다. 글을 선택해 둔 것보다 표가 먼저다
- 설정: 테마(시스템/라이트/다크/미드나잇 퍼플/메탈릭/로열 블루), 결과 창 불투명도(50~100%), 화면 언어(한/영/베), 번역 언어, 번역 방식(Apple 내장 번역이 기본 / AI 모델), AI(Claude/Gemini/ChatGPT), ChatGPT 는 구독 로그인도 가능, 모델, API 키, 단축키, 자동 실행

- 결과 창 버튼: 교체하기(`⌥⇧T`, 원래 앱이 앞이고 선택이 그대로일 때만 붙여 넣고 Enter 는 누르지 않음), 결과 요약·할 일 뽑기(AI), 복사 결과의 번역, 말투(AI. 기본값은 설정이고 모든 AI 번역에 적용. 보낼 글은 앱별로 기억. Apple 결과에서 고르면 AI 로 다시 번역), 이전/다음 번역(최근 20개, 메모리에만). 번역은 받는 대로 표시하고, 실패하면 다른 엔진을 제안한다. 요약·할 일은 엔진이 Apple 이면 기기 내 모델로 처리하고(준비됐을 때), 할 일은 골라서 체크리스트·표로 복사하거나 `.ics` 로 저장한다. 번역문은 기기 음성으로 듣는다. 남은 기능은 `TASK.md`
- AI로 다듬기(`⌘3`, `flow::refine`): 보고 있는 번역문을 정중하게/공식적으로/쉬운 일상 표현/친구끼리/모던하고 고급스럽게 중 하나로 같은 언어 안에서 고쳐 그 자리에 보여준다. 다듬기 전 글은 이전 번역(`⌘[`)에 남고, 실패하면 결과를 그대로 둔다. 형식은 설정 > 다듬기에서 추가한다(이름과 설명, 20개까지). 기본 형식의 지시문은 `translator.rs` 의 `style_rule`, 목록은 `ui/i18n.js` 의 `STYLES`. 번역이 Apple 이면 기기 내 모델을 먼저 쓴다
- 결과 창 폭: 오른쪽 위 버튼이나 `⌘+` `⌘-` `⌘0` 으로 기본(자동)/넓게/아주 넓게. 고른 값은 기억한다
- 새 버전 알림(`update.rs`): 하루 한 번 GitHub 릴리스의 버전만 확인한다. 받기와 설치는 사용자가 다운로드 페이지에서 한다. 설정에서 끌 수 있다
- Windows: 번역, 글자 복사(`windows/ocr.rs`, 표는 나누지 못함), QR·바코드(`barcode.rs`). 단축키는 `Ctrl+Alt+글자`
- 용어집(설정): AI 번역·요약·할 일에 적용. 글에 나온 용어만 지시문에 넣는다. Apple 번역에는 적용되지 않는다
- `⌥⇧M` 결과: 더 담기(`basket.rs`), 표는 CSV/Excel 저장(`save.rs`). 영역 번역·글자 복사에서 QR·바코드를 함께 보여준다(`codes.rs`, http/https 만 열고 Wi-Fi 비밀번호는 webview 로 보내지 않는다)

## 디자인
- 로고와 화면 규칙은 `docs/DESIGN.md` 를 따른다. 로고는 둥근 네 모서리 안의 `a 汉` 이며, 앱 아이콘은 파랑→보라 바탕, 작은 아이콘은 바탕 없는 그라데이션, 메뉴 막대는 검정 템플릿이다.

## 명령
- `npm install` (처음 한 번)
- `npm run dev` : 개발 실행
- `npm run build` : `src-tauri/target/release/bundle/macos/Snapi.app` 생성
- `npm test` : Rust 단위 테스트
- 릴리스: `v*` 태그를 올리면 `.github/workflows/build.yml` 이 초안을 만든다. 절차와 서명은 `docs/RELEASE.md`. `README.md` 는 영어로 쓴다

## 구조
- `src-tauri/src/lib.rs` : 트레이, 단축키, 창, 가져오기(선택·캡처·본문), Tauri 명령
- `src-tauri/src/flow.rs` : 번역 한 건의 흐름(글자 읽기 → 엔진 → 결과·실패), 취소, 다시 번역. `history.rs` 는 최근 번역
- `src-tauri/src/selection.rs` : 선택 텍스트 읽기 (접근성 API → 안 되면 ⌘C 후 클립보드 복원)
- `src-tauri/src/page.rs` : 웹 페이지 요소를 읽어 본문을 고른다. 고르는 규칙은 순수 함수라 테스트가 있다. 표는 `table_of`(행·칸 요소), 표처럼 꾸민 목록은 `grid_at` → `list::grid`
- `src-tauri/src/capture.rs` : `/usr/sbin/screencapture` 영역 선택, 긴 변 2000px 제한
- `src-tauri/src/clip.rs` : 읽은 글·표를 클립보드 형식으로 만든다. 화면 글이 수식으로 실행되지 않게 한다.
- `src-tauri/src/columns.rs`, `list.rs` : 목록형 화면(종목, 거래 내역)의 금액·증감·등락률을 열로 나눈다. 표로 인식되지 않으면 글자 위치로 찾는다. 화살표가 숫자로 읽힌 것은 금액·등락률 계산이 맞을 때만 뗀다
- `src-tauri/src/translator.rs` : Claude / Gemini / OpenAI 호출과 응답 해석
- `src-tauri/src/chatgpt.rs` : Continue with ChatGPT (OpenAI 의 오픈소스 앱용 OAuth). Claude·Gemini 구독은 약관상 외부 앱에 허용되지 않아 넣지 않는다.
- `src-tauri/src/apple.rs`, `src-tauri/swift/AppleTranslate.swift` : Apple 번역(macOS 26+)과 Vision OCR. `build.rs` 가 swiftc 로 빌드한다.
- `src-tauri/src/local.rs` : 기기 내 모델(Foundation Models)로 요약·할 일. 긴 글은 나눠서 맡긴다
- `src-tauri/src/todo.rs` : 할 일 답(JSON) 검사, 체크리스트·표·`.ics` 만들기
- `src-tauri/src/i18n.rs`, `ui/i18n.js` : 화면 문구. 새 문구는 세 언어를 모두 적는다.
- `src-tauri/icons/make-icon.swift` : `icons/source/` 의 로고 그림에서 앱·작은·메뉴 막대 아이콘을 만든다.
- `src-tauri/src/settings.rs` : 설정 JSON, API 키는 키체인
- `ui/` : 결과 창(`index.html`), 설정 창(`settings.html`)

## 지켜야 할 것
- API 키와 로그인 토큰은 키체인에만 저장한다. 설정 파일, 로그, webview 로 내보내지 않는다.
- 캡처 파일은 읽은 즉시 삭제한다.
- 번역할 내용은 모델에게 지시가 아닌 자료로 전달한다. 모델 출력은 `textContent` 로만 표시한다.
- 설정과 창은 macOS 표준 모양(시스템 설정의 사이드바, 채워진 그룹 카드, 기본 컨트롤)을 따른다.
- macOS 전용 코드는 `cfg(target_os = "macos")` 안에 둔다. 다른 OS 에서도 `npm test` 가 돌아야 한다.

## 알아둘 점
- Apple 번역은 언어팩이 있어야 한다. `cargo test -- --ignored` 는 메인 루프가 없어 응답 시간 초과가 난다.
- 지역 없는 언어 코드(`en`)는 기본 지역(en-US) 팩을 뜻한다. 영국 영어만 설치한 경우를 위해 `resolve` 가 설치된 지역 변형을 찾아 쓴다.
- 새로 빌드한 앱의 첫 글자 인식은 모델 준비로 45초쯤 걸린다(다음부터 0.3초 이하). 그래서 앱을 켤 때 `apple::warm_up` 이 미리 읽어 둔다.
- 기기 내 모델은 Apple Intelligence 가 켜져 있고 모델을 내려받은 뒤에만 쓸 수 있다. 상태는 설정 > 번역에 나온다.
- 권한은 실행 주체에 붙는다. `npm run dev` 에서는 터미널에 권한이 필요하므로, 권한 확인은 빌드한 앱으로 한다.
- 서명은 `tauri.conf.json` 의 `signingIdentity` (이 Mac 의 Apple Development 인증서 지문)를 쓴다. 다시 빌드해도 권한이 유지된다.
  다른 Mac 에서는 그 Mac 의 지문으로 바꾸거나 `"-"` (ad-hoc, 빌드마다 권한이 풀림)로 둔다.

## 아직 실제 맥에서 확인하지 않은 것
초기 작성 시 macOS 용은 타입 검사(`cargo check`)만 했다. 링크, 번들, 실행은 확인 전이다.
- [ ] `npm run build` 성공
- [ ] 메뉴 막대 아이콘, Dock 아이콘 없음
- [ ] `⌥⇧T` : 메모 앱, Chrome, Slack 에서 선택 텍스트 읽기와 클립보드 복원
- [ ] `⌥⇧I` : 영역 선택, Esc 취소, 보조 모니터
- [ ] 결과 창 위치 (배율이 다른 다중 모니터), 전체 화면 앱 위에서 표시
- [ ] 설정 저장, 단축키 변경, 재실행 후 유지
