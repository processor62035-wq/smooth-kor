# ChatGPT 사용 한도 연결

다운로드할 파일은 **smooth.exe 하나**입니다. ChatGPT 연결 기능과 브라우저 확장 파일이 EXE 안에 포함되어 있습니다.

## 처음 연결하기

1. [릴리스](https://github.com/processor62035-wq/smooth-kor/releases/tag/v0.5.0) 상단의 최신 `smooth.exe`를 내려받습니다. 기존 Smooth를 종료하고 파일을 교체한 뒤 실행하세요.
2. **설정 → AI 사용 한도 → ChatGPT 연결**을 누릅니다. Smooth가 확장 파일과 브라우저 연결 설정을 준비하고 안내 페이지 및 탐색기를 엽니다.
3. Chrome의 `chrome://extensions` 또는 Edge의 `edge://extensions`에서 **개발자 모드**를 켭니다. **압축해제된 확장 프로그램을 로드**를 눌러 함께 열린 `extension` 폴더를 선택합니다. 위치는 `%LOCALAPPDATA%\Smooth\ChatGPTBridge\extension`입니다.
4. 같은 브라우저에서 [ChatGPT](https://chatgpt.com)에 로그인한 뒤 **Smooth · ChatGPT 사용 한도** 확장 아이콘을 클릭합니다. `OK`가 표시되면 연결됐습니다.
5. Smooth의 **설정 → AI 사용 한도 → ChatGPT**를 켭니다. 바에서 AI 사용 한도를 누르면 최신 로컬 기록을 읽습니다.

브라우저 확장 허용은 Chrome·Edge에서 최초 한 번 직접 해야 합니다. 별도 ZIP, 연결 EXE, PowerShell 스크립트는 필요하지 않습니다. EXE를 다른 폴더로 옮겼다면 **ChatGPT 연결**을 다시 눌러 경로를 갱신하세요. 이전 ZIP 방식으로 확장을 설치했다면 같은 확장 폴더와 식별자를 그대로 사용하므로 연결 버튼으로 설정을 갱신할 수 있습니다.

## 표시와 갱신

- 브라우저 실행 중 약 5분마다 갱신합니다. 확장 아이콘을 클릭하면 웹 데이터를 즉시 새로 읽습니다.
- Smooth는 바에 AI 영역이 있으면 약 1분마다 읽습니다. 확장에 `!`가 표시되면 아이콘 위에 포인터를 올려 오류 설명을 확인하세요.
- 웹 응답에 별도 모델 한도가 포함되면 함께 표시합니다. 공유 한도만 제공되는 계정에서는 공통 잔여량을 보여 줍니다. ChatGPT와 Codex의 공유 사용률을 더하지 마세요.
- 데이터를 제공하지 않는 계정에서는 한도를 표시하지 않습니다. 실패를 0% 사용량으로 바꾸지 않습니다. 30분 넘게 갱신되지 않은 수치는 숨깁니다.
- 공개 지원 API가 아닌 ChatGPT 웹 내부 조회를 사용하므로 요금제나 서비스 변경에 따라 조회가 중단될 수 있습니다.

## 개인정보와 연결 해제

로그인 쿠키와 일시적인 액세스 토큰은 브라우저 확장이 `chatgpt.com`에 요청할 때만 사용합니다. Smooth로 보내거나 디스크에 저장하지 않습니다. 대화 내용은 읽지 않습니다. 한도의 이름, 사용률, 기간, 초기화 시각과 조회 시각만 `%LOCALAPPDATA%\Smooth\chatgpt-usage.json`에 저장합니다.

확장을 제거하면 웹 조회가 중단됩니다. Smooth에서 ChatGPT 토글을 끄면 표시가 중단됩니다. Smooth를 제거하면 이 기능의 브라우저 연결 등록도 해제됩니다. 확장 및 사용자 데이터는 별도로 지울 수 있습니다.

## 개발 및 검증

```powershell
cargo test -p smooth-core --locked
node --test integrations/chatgpt/extension/usage.test.mjs integrations/chatgpt/extension/background.test.mjs
cargo build --release --locked -p smooth-shell
```

확장 파일은 빌드할 때 EXE에 포함됩니다. `smooth.exe --chatgpt-setup`으로도 같은 연결 안내를 열 수 있습니다. 브라우저가 이 EXE를 호출할 때는 창이나 작업 표시줄을 건드리지 않고 네이티브 메시지만 처리합니다. 자동 테스트는 합성 응답을 사용합니다. 실제 계정 조회와 Windows 브라우저 설치는 별도 확인이 필요합니다.

[공유 한도에 대한 OpenAI 안내](https://help.openai.com/en/articles/20001625-understanding-chatgpt-and-codex-shared-usage-limits) · [Chrome 네이티브 메시징 문서](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging)
