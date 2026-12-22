# Snapi

<img src="src-tauri/icons/icon.png" width="128" alt="Snapi 로고">

선택한 텍스트나 화면 영역을 번역하는 macOS 메뉴 막대 앱. 화면 언어는 한국어, 영어, 베트남어.

번역 엔진은 두 가지다.
- **Apple 내장** (macOS 26 이상의 기본값): API 키 없이 기기에서 처리한다. 언어팩은 시스템 설정 > 일반 > 언어 및 지역 > 번역 언어에서 내려받는다.
- **AI 모델** (Claude, Gemini, ChatGPT): API 키가 필요하고 (ChatGPT 는 구독 로그인도 가능), 선택한 텍스트와 이미지가 해당 회사로 전송된다. macOS 13~25 에서는 이 방식만 쓸 수 있다.

## 준비
- Xcode Command Line Tools: `xcode-select --install`
- Rust (stable): https://rustup.rs
- Node.js 20 이상

## 빌드와 설치
```bash
npm install
npm run build
cp -R src-tauri/target/release/bundle/macos/Snapi.app /Applications/
open /Applications/Snapi.app
```

## 권한
처음 실행하면 설정 창이 안내한다. 시스템 설정 > 개인정보 보호 및 보안에서 허용한다.

| 권한 | 쓰는 곳 |
|---|---|
| 기기 제어 및 데이터 접근 (이전 macOS: 손쉬운 사용) | 선택한 텍스트 읽기 |
| 화면 및 시스템 오디오 녹음 (이전 macOS: 화면 기록) | 화면 영역 번역. 허용한 뒤 앱을 다시 실행한다 |

`src-tauri/tauri.conf.json` 의 `signingIdentity` 는 개발용 인증서 지문이다. 다른 Mac 에서는 `security find-identity -p codesigning` 으로 확인한 지문이나 `"-"` 로 바꾼다. 배포(공증) 서명은 아직 없다.

## 사용
| 단축키 | 동작 |
|---|---|
| ⌥⇧T | 드래그해 둔 텍스트 번역 |
| ⌥⇧I | 영역을 지정해 번역 (Esc 로 취소) |
| ⌥⇧M | 영역의 글자를 클립보드에 복사. 표는 칸을 나눠 복사 (기기에서 처리) |
| ⌘C, Return | 결과 창에서 번역 복사 |
| Esc, ⌘W | 결과 창 닫기 |

- 글자 복사로 담은 표는 Excel, Google Sheets 에 붙여 넣으면 셀로 나뉜다 (표 인식은 macOS 26 이상).
- 메뉴 막대 메뉴에서도 번역을 실행하고 번역 언어를 바꿀 수 있다.
- 결과 창에서 번역 언어를 고르면 같은 내용을 다시 번역한다.
- 설정은 일반(화면 언어, 테마, 결과 창 불투명도, 로그인 시 열기), 번역, 단축키, 권한으로 나뉘며 바꾸는 즉시 적용된다.
- 선택한 글을 바로 읽지 못하는 앱에서는 ⌘C 로 읽은 뒤 클립보드를 되돌린다.
- API 키는 키체인에만 저장하며 설정에서 삭제할 수 있다.

## 웹 본문 가져오기 `⌥⇧H`
브라우저의 기사 위에 마우스를 올리고 누르면 본문 글만 복사해 보여준다. 이미지, 메뉴, 사이드바는 뺀다.
시작할 곳(제목이나 첫 문장)을 선택하고 누르면 **그 지점부터 본문 끝까지** 가져온다.
범위가 맞지 않으면 **넓게 / 좁게** 로 조정하고, 그대로 번역·요약·할 일 뽑기를 할 수 있다.

## 결과 창에서 이어 하기
- **교체하기** (`⌘Return`): `⌥⇧T` 로 번역한 글을 원래 입력창에 바꿔 넣는다. 내 번역 언어로 쓴 글은 "보낼 언어"로 번역한다. Enter 는 누르지 않는다.
- **엔진 전환**: AI 키나 로그인이 있으면 결과 창에서 Apple / Claude / Gemini / ChatGPT 를 골라 다시 번역한다. 설정은 바뀌지 않는다.
- **결과 요약 / 할 일 뽑기**: AI 모델의 키나 로그인이 필요하다.

## ChatGPT 구독 로그인
설정 > 번역에서 AI > ChatGPT, 인증 방식 > ChatGPT 구독 로그인을 고르고 "Continue with ChatGPT" 를 누른다.
OpenAI 가 [오픈소스·로컬 앱용](https://developers.openai.com/siwc/token-sharing-open-source)으로 제공하는 방식이며,
계정이나 OpenAI 의 프로그램 상태에 따라 쓸 수 없을 수 있다. 사용량은 ChatGPT 요금제 한도에서 차감된다.
Claude, Gemini 는 외부 앱의 구독 로그인을 허용하지 않아 API 키만 지원한다.
