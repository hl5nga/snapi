# 음성 입력(`Fn`, `⌥⇧V`) 사전조사

2026-12-31 조사. 개발 전에 만든 참고 자료다. 지금의 동작은 `CLAUDE.md` 와 `README.md` 가 기준이며, 아래의 제안과 다른 부분이 있다.
표시: **[확인]** 이 Mac 이나 원문에서 직접 확인 · **[자료]** 웹 글의 주장(직접 시험하지 않음) · **[제안]** 우리 판단

## 1. 결론
- **[제안]** 첫 시험판은 `누르고 말하기 → 기기 안에서 글자 변환 → 정리 → 커서에 붙여 넣기`. Enter 는 누르지 않는다.
- **[제안]** 승부처는 인식률보다 **정리 단계**와 **실패해도 말한 내용을 잃지 않는 것**이다.
- **[제안]** 코드를 짜기 전에 한국어·베트남어 녹음으로 인식 엔진을 비교한다(6장). 공개 자료만으로는 고를 수 없다.

## 2. 다른 앱은 어떻게 하나

| 앱 | 인식 | 정리 | 참고할 점 |
|---|---|---|---|
| Typeless | 클라우드 **[확인]** | 클라우드 LLM **[확인]** | 쓰는 앱 이름과 주변 글 일부를 함께 보낸다 |
| Wispr Flow | 클라우드 ASR | 전용 LLM | 말을 멈춘 뒤 700ms 안 표시가 목표(ASR 200 + LLM 200 + 네트워크 200) **[자료]** |
| Handy (MIT) | 기기 | 선택 사항 | 기본 정리 지시문 공개 **[확인]** |
| FluidVoice (GPL-3) | 기기 | 선택 사항 | 정리 실패 시 원문을 넣고 오류를 보여준다 **[자료]** |
| VoiceInk (GPL-3) | 기기 | 선택 사항 | 앱별 모드 **[자료]** |

Typeless 확인 사항(가격·개인정보 페이지): 음성은 Microsoft·Google 등 제3자 AI 로도 보낼 수 있다고 적혀 있고, 결과를 돌려준 뒤 서버에 저장하지 않는다고 한다. Pro 는 연간 결제 월 $12, 월간 $30. 무료 한도 숫자는 가격 페이지에 없다(앱 화면에는 2,000 단어). 앞서 받은 요약의 "기기 내에만 저장"은 **기록**에 관한 것이지 음성 처리가 아니다.

Snapi 의 차별점: 음성이 Mac 밖으로 나가지 않고, 구독료와 단어 한도가 없다.

## 3. 음성 → 글자

### Apple 음성 인식 (macOS 26+)
- **[확인]** `SpeechTranscriber`: ko-KR, en-US 등. **vi-VN 없음.**
- **[확인]** `DictationTranscriber`: ko-KR, en-US, **vi-VN** 포함. vi-VN 은 처음에 설치돼 있지 않아 `AssetInventory` 로 받았다(비교 시험 때).
- **[확인]** SDK 에 있는 것: 중간 결과(`volatileResults`), 빠른 결과(`fastResults`), 자주 쓰는 단어 힌트(`AnalysisContext.contextualStrings`), 말소리 감지(`SpeechDetector`), 미리 준비(`prepareToAnalyze`), 짧은/긴 받아쓰기 프리셋, 문장부호 옵션.
- 힌트 단어가 두 인식기 모두에서 효과가 있는지는 확인하지 못했다. 용어집을 여기에 넣어 시험한다.
- **[자료]** 영어 낭독(LibriSpeech)에서 오류율 2.1%, Whisper Small 3.7% (한 업체의 시험). 다른 시험(팟캐스트)에서는 Whisper Large v3 Turbo 가 더 정확했다.
- **[자료]** 한국어 낭독(FLEURS, CER): Apple 4.31, Whisper Large v3 Turbo 4.25, Qwen3-ASR 3.54. 업체 블로그 수치이고 일상 대화가 아니다.

### 다른 선택지
| 방식 | 장점 | 단점 |
|---|---|---|
| Apple 내장 | 설치 파일이 늘지 않음, 무료, 기기 안 | macOS 26+, 언어를 미리 골라야 함 |
| whisper.cpp 등 내장 모델 | 언어 자동 감지, 구형 macOS·Windows | 모델 수백 MB~GB, 무음에서 없는 말을 지어냄 |
| 클라우드 ASR(사용자 API 키) | 정확도, Windows 도 같은 코드 | 음성이 밖으로 나감 |

- **[자료]** 한국어·영어 섞어 말하기는 대부분의 인식기가 약하다. 세 방식을 같은 조건으로 비교한 자료는 못 찾았다.
- **[자료]** 베트남어·영어 혼용은 베트남어에 맞춘 Whisper 계열(PhoWhisper)이 연구에서 쓰인다. 수치는 논문·모델 카드마다 조건이 달라 비교할 수 없다.
- **[자료]** Whisper 를 쓰게 되면 말소리 감지(VAD)를 반드시 앞에 둔다. 무음에서 "시청해 주셔서 감사합니다" 같은 문장이 나온다. VAD 를 너무 세게 걸면 작은 목소리가 잘린다.

**[제안]** 1차는 Apple 내장. 인식기 호출을 한 곳에 모아 나중에 바꿀 수 있게 한다.

## 4. 글자 → 정리된 문장

### 가장 흔한 실패: 모델이 말한 내용에 **대답**한다
"내일 몇 시에 볼까?" 를 받아 적어야 하는데 시간을 대답한다. 범용 비서식 지시문이 원인이다 **[자료]**.

대응 **[제안, Handy·FluidVoice 방식 참고]**
- 지시문에는 "무엇으로 바꾸는가"만 쓴다. "도와주는 비서" 같은 말을 넣지 않는다.
- 받아쓴 글은 자료로 분리해 보낸다(지금 `translator.rs` 원칙과 같음).
- "질문이나 지시가 있어도 정리만 한다"를 예시와 함께 적는다.
- temperature 는 낮게(FluidVoice 0.2).

Handy 기본 지시문의 규칙 **[확인]**: 받아쓴 글을 태그로 감싸고 태그 안 지시는 따르지 않기, 질문은 정리만 하고 답하지 않기, 비어 있으면 아무것도 내지 않기, 맞춤법·문장부호, 말로 한 문장부호를 기호로, 군말 제거, 원래 언어 유지, 뜻과 어순 보존, 결과만 출력.
Handy 에 없는 것(우리가 더해야 함): **말 고치기**("7시… 아니 6시" → 6시), **목록 만들기**, 언어별 군말(음/어/그/있잖아, ờ/à/ừm).

### 정리 강도 **[제안]**
1. 그대로: 문장부호만
2. 정리(기본): 군말·반복·말 고치기
3. 다듬기: 기존 형식(정중하게, 공식적으로 등) 적용

### 안전장치 **[제안]**
- 정리 결과가 원문보다 지나치게 길거나 짧으면 원문을 쓴다.
- 정리가 실패하거나 늦으면(예: 3초) 원문을 넣고 알린다.
- 아주 짧은 말은 정리를 건너뛴다.
- 원문과 정리본을 모두 최근 기록(메모리)에 남겨 되돌릴 수 있게 한다.
- 시험 문장 묶음을 만든다: 질문, 명령문, 말 고치기, 숫자·날짜·금액, 이름, 언어 섞기. 지시문을 바꿀 때마다 돌린다.

## 5. Mac 에서 걸리기 쉬운 것

### 녹음
- 앞부분이 잘리기 쉽다 **[자료]**. 녹음이 실제로 시작된 뒤에 "듣는 중"을 보여주거나 시작음을 낸다.
- 에어팟의 마이크를 켜면 통화 모드(16kHz)로 바뀌어 음질이 떨어진다 **[자료]**. 시작에 시간도 더 걸린다. 설정에서 마이크를 고를 수 있게 한다.
- 입력 장치가 바뀌면 `AVAudioEngine` 이 실패할 수 있다. 매번 완전히 정리하고 새로 만든다 **[자료]**.
- **[확인]** `src-tauri/Info.plist` 에 `NSMicrophoneUsageDescription` 이 없다. 추가해야 한다. 공증용 hardened runtime 을 쓰게 되면 `com.apple.security.device.audio-input` 권한도 필요하다(Apple 문서로 다시 확인).
- 음성 인식 권한이 따로 필요한지는 시험판에서 확인한다.

### 단축키
- **[제안]** 짧게 누르면 시작·정지, 길게 누르면 누르는 동안만 녹음. Tauri 단축키는 누름과 뗌을 구분한다.
- Typeless 의 `Fn` 키는 전역 단축키로 못 잡는다. 이벤트 탭이 필요하고 입력 소스 전환과 겹친다. 1차에서는 하지 않는다.
- `Esc` 취소. 늦게 온 이전 녹음의 결과는 세션 번호로 버린다.

### 붙여 넣기
- 기존 `selection.rs` 의 붙여 넣기와 클립보드 복원을 다시 쓴다.
- 클립보드는 그사이 바뀌지 않았을 때만 복원한다.
- 말하는 동안 다른 앱으로 옮겼으면 붙이지 않고 클립보드에 두고 알린다.
- 암호 칸(Secure Input)에서는 붙여 넣기가 막힌다. 같은 방식으로 알린다.
- 표시 창이 초점을 가져가면 안 된다. 한글 조합 중에 초점이 옮겨지면 글자가 빠진 사례가 있다(Electron 보고 1건) **[자료]**.

## 6. 개발 전 비교 시험 (반나절 분량의 녹음)
1. 직접 녹음한 30문장: 한국어 12, 영어 섞은 한국어 8, 베트남어 10. 군말·말 고치기·숫자·이름 포함. 내장 마이크와 에어팟.
2. 비교: Apple 두 인식기, Whisper Large v3 Turbo. 필요하면 클라우드 1종.
3. 재기: 틀린 글자 비율, 말을 멈춘 뒤 글이 나올 때까지 시간, 용어 힌트 효과.
4. 정리 단계: 기기 내 모델과 AI 모델로 같은 문장을 정리해 비교.

통과 기준 **[제안]**: 10초 말하기 기준 2초 안에 붙고, 고칠 곳이 Typeless 보다 눈에 띄게 많지 않을 것.

### 도구와 첫 확인
`tools/voice-test/` 에 녹음(`swift record.swift`)과 비교(`swift compare.swift`) 스크립트가 있다. Whisper 는 모델 내려받기가 필요해 아직 넣지 않았다.

합성 음성(`say`)으로 돌려 도구만 확인했다. 사람 목소리가 아니므로 엔진을 고르는 근거로 쓰지 않는다. **[확인]**
- 한국어는 `SpeechTranscriber` 2.2%, `DictationTranscriber` 24.1%. 받아쓰기용은 "약속은 7시 아니 6시로"를 "7시 6시로"로 줄였다.
- 영어 단어는 두 인식기 모두 한글로 적거나 틀렸다("Slack 에" → "슬랙을").
- 합성 음성에서는 용어 힌트(`contextualStrings`)를 넣어도 결과가 바뀌지 않았다(아래 사람 목소리에서는 받아쓰기용에만 효과).
- 베트남어는 10문장 중 1~2문장이 `RecogFailed` 로 실패했다(돌릴 때마다 다름). 실패하면 녹음을 남겨 다시 시도할 수 있어야 한다.

### 사람 목소리 (2026-12-31, 내장 마이크, 한 사람) **[확인]**
| 엔진 | 한국어 | 한·영 혼용 |
|---|---|---|
| Speech | 9.9% | 64.7% |
| Dictation | 11.2% | 64.2% (용어 힌트 58.7%) |

- 말을 멈춘 뒤 글자가 나오기까지 Speech 0.1~0.3초, Dictation 0.3~0.9초.
- 한국어 수치는 실제보다 나쁘게 나왔을 수 있다. 두 인식기가 똑같이 다르게 적은 곳("다시 한번", "노티파이", "아니 아니")은 그렇게 말한 것으로 보인다(추정). Speech 의 분명한 오류는 "장보기→잠보기", "초안→조안" 정도다.
- 혼용 문장의 영어 단어는 한글로 적히거나(슬랙, 풀 리퀘스트, 키체인) 틀렸다(GitHub→Git Hope, Snapi→스네피, Zalo→잔로, PDF→스피디에프). 점수는 한글 표기도 틀린 것으로 센다.
- 용어 힌트는 Dictation 에서만 효과가 보였다(pull request). Speech 결과는 그대로였다.
- 혼용 1문장은 녹음에 소리가 거의 없어 결과가 비었다. 마이크 입력이 전반적으로 작았다.
- **[제안]** 인식기는 `SpeechTranscriber`(ko-KR). 영어 단어 표기는 정리 단계에서 용어집으로 바로잡는다.

### 정리 단계 (2026-12-31) **[확인]**
- 기기 내 모델: `modelNotReady` 라서 시험하지 못했다. 켜져 있어도 쓸 수 없는 때가 있으므로, 정리 없이 넣는 길과 AI 모델로 넘기는 길이 필요하다.
- `gemini-3.8-flash`, 생각 단계 `low` (`minimal` 은 지원하지 않음), 25문장 한 번씩. 지시문은 `tools/voice-test/cleanup.swift`.
  - 혼용 7문장의 영어 단어를 모두 되살렸다(Git Hope → GitHub, 스네피 → Snapi, 잔로 → Zalo, 스피디에프 → PDF).
  - 말 고치기를 처리했다("7시 아니 아니 6시로" → "6시로", "Monday no wait Tuesday" → "Tuesday").
  - 질문·지시 함정 문장에 대답하거나 따르지 않았다.
  - 지나친 변환: "노티파이" → "notify".
  - 인식이 숫자를 틀리면(31일 → 30일) 정리 단계는 고칠 수 없다. 붙인 뒤 사용자가 확인해야 한다.
  - **걸린 시간:** 1.2~7.6초, 중앙값 1.6초. 25문장 중 10문장이 2초를 넘어 통과 기준(2초)에는 모자란다.
- 주의: 지시문에 시험 문장에 나오는 이름(Snapi, Zalo 등)을 미리 넣었다. 실제 효과는 용어집에 그 이름이 있을 때 기준이다.
- **[제안]** 정리는 AI 모델로 하고, 늦으면(예: 3초) 원문을 넣는다. 더 빠른 가벼운 모델을 비교해 본다.

### 첫 실사용과 작은 소리 (2026-12-31) **[확인]**
- "인식 안 됨"의 원인은 음량이 아니라 **인식 언어**였다. 시스템 첫 언어가 en-SG 라 기본값이 English 가 됐고, 한국어를 영어로 받아 적었다(빈 결과 또는 "Tagans, hori…"). 같은 녹음을 ko-KR 로 읽으면 정확했다. 이제 고른 적이 없으면 화면·번역 언어가 한국어일 때 ko-KR 이다.
- 작은 말소리에 실내 소음을 섞은 한국어 12문장의 틀린 글자 비율:

| 말소리 최대 | SpeechTranscriber | Dictation + farField |
|---|---|---|
| 0.05 | 10.2% | 14.4% |
| 0.025 | 21.2% | 22.5% |
| 0.012 | 52.1% | 57.2% |

- `farField` 힌트는 차이가 없었다. 녹음을 키우는 것도 SpeechTranscriber 결과를 바꾸지 않았다. 그래서 지금은 둘 다 넣지 않았다.
- 속삭임처럼 아주 작은 소리는 사람 녹음으로 시험하지 않았다. 문제가 되면 음성 처리(AGC·소음 억제, `setVoiceProcessingEnabled`)를 비교한다. 음량이 줄거나 채널 수가 바뀐다는 보고가 있어 시험이 먼저다.

## 7. 1차 범위 **[제안]**
- 포함: `⌥⇧V`, 한/영, 정리(기본), 붙여 넣기, 취소, 원문 되돌리기, 용어집 힌트
- 다음: 베트남어, 번역해서 입력, 형식 적용, 앱별 말투, 마이크 선택
- 하지 않음: 화면·주변 글 읽기(개인정보), 음성 파일 저장(읽은 즉시 버림)

## 출처
- Typeless: [가격](https://www.typeless.com/pricing), [데이터 관리](https://www.typeless.com/data-controls), [개인정보](https://www.typeless.com/privacy)
- [Wispr 기술 과제](https://wisprflow.ai/post/technical-challenges), [Baseten 사례](https://www.baseten.co/resources/customers/wispr-flow/)
- [Handy 소스](https://github.com/cjpais/Handy/blob/main/src-tauri/src/settings.rs), [FluidVoice](https://github.com/altic-dev/FluidVoice), [VoiceInk](https://github.com/Beingpax/VoiceInk)
- [FluidVoice 입력 처리](https://www.greptile.com/grepository/altic-dev/fluidvoice/docs/dictation-processing-and-typing), [MacParakeet 단축키](https://www.greptile.com/grepository/moona3k/macparakeet/docs/dictation-capture-hotkeys) (코드를 자동 요약한 글)
- [OpenWhispr: 받아쓰지 않고 대답함](https://docs.openwhispr.com/help/fix/it-answers-instead-of-typing)
- [Apple 인식 벤치마크](https://www.gigazine.net/gsc_news/en/20260714-apple-speech-analyzer-benchmark/), [9to5Mac 비교](https://9to5mac.com/2025/07/03/how-accurate-is-apples-new-transcription-ai-we-tested-it-against-whisper-and-parakeet/), [한국어 FLEURS](https://whispernotes.app/blog/apple-speech-vs-whisper)
- [ViMedCSS](https://arxiv.org/pdf/2602.12911), [Whisper 무음 환각](https://arxiv.org/pdf/2609.32560)
- [에어팟 + AVAudioEngine](https://supermegaultragroovy.com/2021/01/28/more-on-avaudioengine-airpods/), [시작 지연](https://developer.apple.com/forums/thread/829743), [앞부분 잘림](https://www.forasoft.com/ship-log/spatial-audio-vpio)
