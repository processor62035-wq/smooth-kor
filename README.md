<!-- smooth-kor-maintenance-ended:v0.6.0 -->
# 유지보수 종료 · 공식 한국어 지원

**[Smooth 공식 v0.6.0](https://github.com/fursonek/smooth/releases/tag/v0.6.0)부터 한국어 UI를 정식 지원합니다.** 이 버전의 언어 목록과 [한국어 번역 파일](https://github.com/fursonek/smooth/blob/v0.6.0/crates/core/src/lang/ko.txt)에서 지원을 확인했습니다.

이에 따라 **smooth-kor 포크의 번역, 원본 동기화, 새 빌드 및 배포를 영구 종료합니다.** 기존 소스코드, 실행 파일, 릴리스 및 기여 기록은 보존합니다.

## 공식판으로 전환하기

1. 실행 중인 Smooth를 종료합니다.
2. [공식 릴리스](https://github.com/fursonek/smooth/releases/tag/v0.6.0)에서 `smooth.exe`를 다운로드하여 기존 실행 파일을 교체합니다.
3. 실행 후 **설정 → 일반 → 언어 → 한국어**를 선택합니다. 영어 화면에서는 **Settings → General → Language**입니다. Windows 언어가 한국어라면 자동 설정도 사용할 수 있습니다.

이 포크에 별도로 추가한 ChatGPT 조회 기능 등은 공식판에서 동일하게 제공되는지 검증하지 않았습니다. 공식판의 지원 범위는 원본 프로젝트의 안내를 확인하세요.

---

이하 내용은 종료 이전의 사용 안내와 개발 기록입니다.

# Smooth 한국어판

Windows 11의 작업 표시줄, 시작 메뉴, 창 전환기와 빠른 설정을 하나로 묶은 한국어 셸입니다. [Smooth 원본](https://github.com/fursonek/smooth)을 바탕으로 만든 비공식 한국어판입니다.

![어두운 테마에서 본 빠른 설정과 홈 패널, 시작 메뉴의 원본 화면](docs/images/dark.jpg)

## 처음 사용하기

1. [한국어판 릴리스](https://github.com/processor62035-wq/smooth-kor/releases)에서 `smooth.exe`를 내려받습니다.
2. 파일을 저장한 폴더에서 PowerShell을 열고 `.\smooth.exe --try`를 실행하면 기존 작업 표시줄과 함께 미리 볼 수 있습니다.
3. 미리 보기를 종료한 뒤 `smooth.exe`를 실행합니다. 처음 설치하면 한국어로 시작합니다. 기존 설정이 있다면 **Settings → General → Language → 한국어**를 선택하세요.

Smooth를 종료하면 Windows 작업 표시줄이 돌아옵니다. 복원되지 않으면 같은 폴더에서 `.\smooth.exe --restore`를 실행하세요.

## 주요 기능

- 바의 앱과 영역을 끌어 순서를 바꾸고, 날짜와 날씨, CPU와 메모리 사용량을 확인합니다.
- 중앙 캡슐에서 음악을 제어하고 타이머를 설정하거나 알림과 로그인 코드를 확인합니다.
- Windows 키로 앱과 파일을 검색하고 Alt+Tab으로 창을 전환합니다.
- **설정 → 개인 정보**에서 클립보드 기록 저장 여부를 선택합니다.

## 한글 입력 수정판

한글 조합 중인 글자를 검색창 안에 표시하고 조합 취소, 확정 및 밑줄 표시를 처리했습니다. Windows x64용 교차 컴파일과 입력 모델 테스트를 통과했으며 실제 Windows IME 동작은 추가 확인이 필요합니다.

## ChatGPT 사용 한도

다운로드는 **smooth.exe 하나**입니다. **설정 → AI 사용 한도 → ChatGPT 연결**에서 전용 Edge 창에 로그인하면 확장 설치 없이 사용 한도를 조회합니다. [연결 안내](integrations/chatgpt/README.md)

Windows에 Microsoft Edge가 설치되어 있어야 합니다. 연결 후 AI 영역이 바에 표시되면 약 5분마다, 숨겨져 있으면 약 10분마다 창 없는 전용 프로필로 갱신하며, 계정에서 제공하는 공유 한도와 별도 모델 한도를 표시합니다. 로그인 만료나 데이터 미제공 시에는 상태를 안내합니다. 웹 내부 조회 방식이므로 실제 계정 및 서비스 정책에 따라 조회되지 않을 수 있습니다. **Codex** 항목은 기존처럼 이 PC의 세션 기록을 읽습니다.

## 업데이트

한국어판은 이 저장소의 정식 릴리스를 확인합니다. 새 버전 알림에서 변경 내용을 읽고 **지금 업데이트**를 누르면 설치합니다. 원본 실행 파일을 덮어쓰면 한국어판 설정이 달라질 수 있습니다.

## 소스코드 배포

실행 파일을 배포할 때 같은 커밋의 **소스코드 ZIP**과 SHA-256을 함께 제공합니다. 배포 파일은 `smooth.exe` 하나로 실행할 수 있습니다. 소스 ZIP은 직접 빌드하거나 변경 내용을 확인할 때 사용합니다.

## 직접 빌드하기

Windows에서 Rust와 Visual Studio C++ 빌드 도구를 설치하고 아래 명령을 실행합니다.

```powershell
cargo test --workspace --locked
cargo build --release --locked -p smooth-shell
.\target\release\smooth.exe --try
```

[원본 영문 설명](README.en.md) · [변경 내역](CHANGELOG.md) · [라이선스](LICENSE)
