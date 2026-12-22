# 릴리스 방법

## 새 버전 내기
1. 버전 세 곳을 같은 번호로 바꾼다: `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`
2. 커밋하고 `main` 에 올린 뒤 태그를 올린다: `git tag v0.4.0`, `git push origin v0.4.0`
3. GitHub Actions 가 Mac(`.dmg`, Apple 칩·Intel 공용)과 Windows(`.exe`) 설치 파일, `SHA256SUMS.txt` 를 담은 **릴리스 초안**을 만든다.
4. 설치 파일을 받아 실행해 본 뒤 GitHub 에서 초안을 공개(Publish)한다. 공개해야 앱에 "새 버전" 알림이 나온다. 시험판(pre-release)은 알리지 않는다.

## 지금의 서명 상태
| | 상태 | 받는 사람이 겪는 일 |
|---|---|---|
| macOS | ad-hoc 서명, 공증 없음 | 처음 열 때 시스템 설정 > 개인정보 보호 및 보안 > "그래도 열기". 새 버전을 설치하면 권한을 다시 허용해야 한다 |
| Windows | 서명 없음 | SmartScreen 경고에서 "추가 정보 > 실행" |

## Mac 서명과 공증을 붙이려면
Apple Developer Program(유료) 가입 후 저장소의 Settings > Secrets and variables > Actions 에 아래 값을 직접 등록한다. 코드는 바꾸지 않아도 태그 빌드가 서명과 공증을 한다(아직 실제 인증서로 시험하지 못했다).

| 이름 | 내용 |
|---|---|
| `APPLE_CERTIFICATE` | Developer ID Application 인증서(.p12)를 base64 로 바꾼 값 |
| `APPLE_CERTIFICATE_PASSWORD` | .p12 암호 |
| `APPLE_SIGNING_IDENTITY` | `Developer ID Application: 이름 (팀ID)` |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | 공증용 Apple 계정, 앱 암호, 팀 ID |
