# 확장 없이 ChatGPT 사용 한도 연결

다운로드하여 실행할 파일은 **smooth.exe 하나**입니다. Windows에 설치된 Microsoft Edge의 전용 로그인 창을 사용합니다. 브라우저 확장이나 별도 연결 프로그램을 설치할 필요가 없습니다.

## 처음 연결하기

1. [릴리스](https://github.com/processor62035-wq/smooth-kor/releases/tag/v0.5.0) 상단의 최신 `smooth.exe`를 내려받습니다. 실행 중인 Smooth를 종료하고 파일을 교체한 뒤 실행하세요.
2. **설정 → AI 사용 한도 → ChatGPT 연결**을 누릅니다.
3. 열린 전용 Edge 창에서 ChatGPT에 로그인합니다. 이 창은 일반 Edge 프로필과 별개이므로 처음 한 번은 다시 로그인해야 합니다. 정상적으로 사용 한도를 가져오면 창이 닫히고 연결 완료 안내가 나옵니다.
4. Smooth의 **ChatGPT** 토글을 켭니다. 이후 AI 영역을 바에 표시하면 약 5분마다, 숨기면 약 10분마다 사용 한도를 조회합니다.

조회할 때는 같은 전용 프로필을 사용하는 창 없는 Edge 프로세스가 잠시 실행됩니다. Microsoft Edge가 설치되어 있어야 합니다. EXE를 옮겨도 별도 연결 프로그램 등록은 필요하지 않습니다. 이전 버전에서 설치했던 Smooth 브라우저 확장은 삭제해도 됩니다.

## 표시하는 데이터

- ChatGPT 웹이 제공하는 사용률과 초기화 시각을 표시합니다. 별도 모델 한도가 응답에 포함되면 함께 표시합니다. 공유 한도만 제공되는 계정은 공통 잔여량을 표시합니다.
- 전용 창에 로그인한 계정의 데이터입니다. 다른 브라우저나 다른 기기에 로그인한 계정과 자동으로 연결하지 않습니다.
- 로그인 만료 또는 계정에서 한도 미제공이 확인되면 자동 조회를 멈추고 설정에 상태를 표시합니다. **ChatGPT 연결**로 다시 로그인할 수 있습니다.
- 일시적인 네트워크 실패는 다음 주기에 재시도합니다. 실패를 0% 사용량으로 바꾸지 않으며 30분 넘게 갱신되지 않은 수치는 숨깁니다.
- 웹 내부 조회를 사용하므로 요금제, 로그인 정책 및 서비스 변경에 따라 조회되지 않을 수 있습니다. 로그인 화면에서 추가 인증이나 확인이 필요하면 직접 완료해야 합니다.

## 데이터 보관 및 연결 해제

로그인 세션은 Edge가 `%LOCALAPPDATA%\Smooth\ChatGPTDirectProfile`에 관리합니다. Smooth는 암호를 입력하거나 대화 내용을 읽지 않습니다. 조회용 로그인 정보는 이 프로필의 페이지 안에서만 사용하며, Smooth로 전달하는 응답은 한도 이름과 사용률, 기간, 초기화 및 조회 시각으로 제한합니다. 숫자 기록은 `%LOCALAPPDATA%\Smooth\chatgpt-usage.json`에 저장합니다.

표시와 자동 갱신을 멈추려면 Smooth에서 ChatGPT 토글을 끄세요. 연결 기록까지 제거하려면 Smooth를 종료하고 위 전용 프로필 폴더와 사용량 JSON 파일을 삭제하세요. 일반 Edge 프로필은 이 기능의 대상이 아닙니다.

## 검증 범위

수치 검증, 로컬 연결 주소 제한, 조회 스크립트의 로그인 정보 제외 및 오류 처리를 합성 데이터로 테스트합니다. Windows 대상 코드 검사와 Windows x64 빌드를 수행합니다. 실제 Windows의 Edge 로그인과 실제 계정 조회는 별도 검증이 필요합니다.

```powershell
cargo test -p smooth-core --locked
node --test integrations/chatgpt/usage.test.mjs integrations/chatgpt/query.test.mjs
cargo build --release --locked -p smooth-shell
```

새 버전마다 실행 파일과 같은 커밋의 소스코드 ZIP 및 SHA-256을 함께 제공합니다.

[Microsoft Edge의 전용 프로필 및 연결 방식](https://learn.microsoft.com/en-us/microsoft-edge/devtools/protocol) · [OpenAI 공유 한도 안내](https://help.openai.com/en/articles/20001625-understanding-chatgpt-and-codex-shared-usage-limits)
