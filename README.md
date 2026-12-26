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

다운로드는 **smooth.exe 하나**로 유지합니다. **설정 → AI 사용 한도 → ChatGPT 연결**에서 EXE에 포함된 확장 파일과 연결 설정을 준비합니다. [브라우저 등록 안내](integrations/chatgpt/README.md)에 따라 Chrome 또는 Edge 확장을 최초 한 번 허용하면 ChatGPT 웹에서 조회한 사용률과 초기화 시각을 AI 영역에 표시합니다. 웹 응답에 모델별 한도가 있을 때 함께 표시합니다. 공유 한도만 제공되는 계정에서는 공통 잔여량을 보여 줍니다.

웹 내부 조회를 사용하므로 서비스 변경이나 요금제에 따라 조회가 안 될 수 있습니다. 브라우저가 실행 중일 때 5분 간격으로 갱신하며, 30분 넘게 갱신되지 않은 수치는 숨깁니다. **Codex** 항목은 기존처럼 이 PC의 Codex 세션 기록을 읽습니다.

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
