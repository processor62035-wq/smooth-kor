# ChatGPT 사용 한도 연결

Smooth의 **AI 사용 한도**에 ChatGPT 웹에서 조회된 사용률과 초기화 시각을 표시합니다. 공유 한도 외에 웹 응답에 별도 모델 한도가 포함되면 함께 표시합니다.

## 설치

Windows 11의 Chrome 또는 Edge에서 사용할 수 있습니다.

1. [릴리스](https://github.com/processor62035-wq/smooth-kor/releases/tag/v0.5.0) 상단에서 **ChatGPT 연동 패키지 ZIP**을 다운로드하고 전체 압축을 풉니다.
2. Smooth를 종료하고 패키지의 `smooth.exe`로 기존 실행 파일을 교체한 뒤 실행합니다.
3. 압축을 푼 폴더에서 PowerShell을 열고 `powershell -NoProfile -ExecutionPolicy Bypass -File .\Install.ps1`을 실행합니다. 현재 사용자 계정에 연결 프로그램을 등록하므로 관리자 권한은 필요하지 않습니다.
4. Chrome의 `chrome://extensions` 또는 Edge의 `edge://extensions`에서 **개발자 모드**를 켭니다. **압축해제된 확장 프로그램을 로드**를 눌러 `%LOCALAPPDATA%\Smooth\ChatGPTBridge\extension`을 선택합니다.
5. 같은 브라우저에서 [ChatGPT](https://chatgpt.com)에 로그인한 뒤 **Smooth · ChatGPT 사용 한도** 확장 아이콘을 클릭합니다. `OK`가 표시되면 연결된 것입니다.
6. Smooth의 **설정 → AI 사용 한도 → ChatGPT**를 켭니다. 바에서 AI 사용 한도를 누르면 다음 조회가 즉시 시작됩니다.

확장은 브라우저 실행 중 약 5분 간격으로 갱신합니다. Smooth는 바에 AI 영역이 있으면 약 1분 간격으로 파일을 읽습니다. 확장 아이콘을 클릭하면 즉시 웹 데이터를 새로 읽습니다. 확장에 `!`가 표시되면 아이콘 위에 포인터를 올려 오류 설명을 확인하세요.

## 표시되는 데이터

- ChatGPT 웹 응답에 있는 사용률과 초기화 시각을 사용합니다. 모델별 한도를 보내지 않는 계정은 공유 한도만 표시합니다.
- ChatGPT와 Codex의 공유 한도가 적용된 요금제에서는 양쪽에서 사용한 공통 잔여량입니다. 두 항목의 사용률을 더하지 마세요.
- 계정이나 요금제에서 데이터를 제공하지 않으면 표시하지 않습니다. 조회 실패를 0% 사용량으로 바꾸지 않습니다.
- 브라우저를 닫거나 로그아웃하면 갱신되지 않습니다. 30분 넘게 갱신되지 않은 기록은 표시에서 제외합니다.
- 공개 지원 API가 아닌 `chatgpt.com` 웹 내부 조회를 사용하므로 서비스 변경에 따라 연결이 중단될 수 있습니다.

## 개인정보와 제거

로그인 쿠키와 일시적인 액세스 토큰은 확장이 `chatgpt.com`에 요청할 때만 사용합니다. Smooth로 보내거나 디스크에 저장하지 않습니다. 대화 내용은 읽지 않습니다. 기본 공유 한도와 추가 한도의 이름, 사용률, 기간, 초기화 시각 및 조회 시각만 `%LOCALAPPDATA%\Smooth\chatgpt-usage.json`에 저장합니다. 네이티브 연결 프로그램은 이 형식 외의 필드를 거부합니다.

연결을 끊으려면 브라우저에서 확장을 제거하고 `%LOCALAPPDATA%\Smooth\ChatGPTBridge\Uninstall.ps1`을 실행하세요. Smooth의 ChatGPT 토글을 꺼도 표시가 중단됩니다. 저장된 사용률을 지우려면 위 JSON 파일을 삭제하세요.

## 개발 및 검증

```powershell
cargo test -p smooth-core --locked
node --test integrations/chatgpt/extension/usage.test.mjs integrations/chatgpt/extension/background.test.mjs
cargo build --release --locked -p smooth-shell -p smooth-core --bin smooth --bin smooth-chatgpt-bridge
python scripts/package_chatgpt.py target/release
```

확장, 연결 프로그램, 설치 스크립트가 모두 필요합니다. 자동 테스트는 합성 응답으로 데이터 검증과 전달을 확인합니다. 실제 계정 조회와 Windows 브라우저의 확장 설치는 별도 확인이 필요합니다.

[공유 한도에 대한 OpenAI 안내](https://help.openai.com/en/articles/20001625-understanding-chatgpt-and-codex-shared-usage-limits) · [Chrome 네이티브 메시징 문서](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging)
