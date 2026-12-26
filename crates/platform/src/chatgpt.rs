//! Own Edge profile, loopback-only DevTools and numerical results. No browser extension.
use serde_json::{json, Value};
use smooth_core::{
    chatgpt::{self, Snapshot},
    store,
};
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::System::Threading::*;

#[derive(Clone, Copy, Debug)]
pub enum Failure {
    MissingEdge,
    Busy,
    Login,
    Unavailable,
    Failed,
    Cancelled,
}
impl Failure {
    pub fn message(self) -> &'static str {
        match self {
            Self::MissingEdge => "Microsoft Edge is required for ChatGPT sign-in",
            Self::Busy => "ChatGPT connection is already running",
            Self::Login => "Sign in again to refresh ChatGPT usage",
            Self::Unavailable => "This account is not reporting usage limits",
            Self::Failed => "Could not refresh ChatGPT usage",
            Self::Cancelled => "ChatGPT sign-in was cancelled",
        }
    }
    fn code(self) -> &'static str {
        match self {
            Self::MissingEdge => "edge",
            Self::Busy => "busy",
            Self::Login => "login",
            Self::Unavailable => "unavailable",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}
type Result<T> = std::result::Result<T, Failure>;
fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs() as i64)
}
fn root() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Smooth"))
}
fn profile() -> Result<PathBuf> {
    Ok(root().ok_or(Failure::Failed)?.join("ChatGPTDirectProfile"))
}
fn status_write(value: &str) {
    if let Some(dir) = root() {
        let _ = store::write_atomic(&dir.join("chatgpt-status.txt"), value.as_bytes());
    }
}
pub fn status() -> &'static str {
    let value = root().and_then(|r| std::fs::read_to_string(r.join("chatgpt-status.txt")).ok()).unwrap_or_default();
    match value.as_str() {
        "connected" => "ChatGPT usage is connected",
        "edge" => Failure::MissingEdge.message(),
        "busy" => Failure::Busy.message(),
        "login" => Failure::Login.message(),
        "unavailable" => Failure::Unavailable.message(),
        "failed" => Failure::Failed.message(),
        "cancelled" => Failure::Cancelled.message(),
        _ => "Sign in to ChatGPT to read usage",
    }
}
fn edge() -> Result<PathBuf> {
    for var in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            let path = PathBuf::from(base).join(r"Microsoft\Edge\Application\msedge.exe");
            if path.is_file() {
                return Ok(path);
            }
        }
    }
    Err(Failure::MissingEdge)
}
struct Lock(HANDLE);
impl Lock {
    fn take() -> Result<Self> {
        unsafe {
            let h = CreateMutexW(None, false, w!(r"Local\SmoothChatGPTDirect")).map_err(|_| Failure::Failed)?;
            let status = WaitForSingleObject(h, 0);
            if status == WAIT_OBJECT_0 || status == WAIT_ABANDONED {
                Ok(Self(h))
            } else {
                let _ = CloseHandle(h);
                Err(Failure::Busy)
            }
        }
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            let _ = ReleaseMutex(self.0);
            let _ = CloseHandle(self.0);
        }
    }
}
struct Http(*mut c_void);
impl Http {
    fn new(handle: *mut c_void) -> Result<Self> {
        if handle.is_null() {
            Err(Failure::Failed)
        } else {
            Ok(Self(handle))
        }
    }
}
impl Drop for Http {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}
struct Socket {
    socket: Http,
    _connection: Http,
    _session: Http,
}
fn request(port: u16, path: &str, upgrade: bool) -> Result<(Http, Http, Http)> {
    unsafe {
        let session = Http::new(WinHttpOpen(w!("Smooth/ChatGPT"), WINHTTP_ACCESS_TYPE_NO_PROXY, None, None, 0))?;
        WinHttpSetTimeouts(session.0, 2000, 2000, 2000, if upgrade { 30000 } else { 2000 }).map_err(|_| Failure::Failed)?;
        let connection = Http::new(WinHttpConnect(session.0, w!("127.0.0.1"), port, 0))?;
        let request = Http::new(WinHttpOpenRequest(connection.0, w!("GET"), &HSTRING::from(path), None, None, std::ptr::null(), WINHTTP_OPEN_REQUEST_FLAGS(0)))?;
        if upgrade {
            WinHttpSetOption(Some(request.0), WINHTTP_OPTION_UPGRADE_TO_WEB_SOCKET, None).map_err(|_| Failure::Failed)?;
        }
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(|_| Failure::Failed)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(|_| Failure::Failed)?;
        let (mut status, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some((&mut status as *mut u32).cast()), &mut size, std::ptr::null_mut())
            .map_err(|_| Failure::Failed)?;
        if status != if upgrade { 101 } else { 200 } {
            return Err(Failure::Failed);
        }
        Ok((request, connection, session))
    }
}
fn targets(port: u16) -> Result<Value> {
    let (request, _connection, _session) = request(port, "/json/list", false)?;
    let mut body = vec![];
    loop {
        let mut bytes = [0; 8192];
        let mut count = 0;
        unsafe {
            WinHttpReadData(request.0, bytes.as_mut_ptr().cast(), bytes.len() as u32, &mut count).map_err(|_| Failure::Failed)?;
        }
        if count == 0 {
            break;
        }
        body.extend_from_slice(&bytes[..count as usize]);
        if body.len() > 256 * 1024 {
            return Err(Failure::Failed);
        }
    }
    serde_json::from_slice(&body).map_err(|_| Failure::Failed)
}
impl Socket {
    fn open(port: u16, path: &str) -> Result<Self> {
        let (request, connection, session) = request(port, path, true)?;
        let socket = Http::new(unsafe { WinHttpWebSocketCompleteUpgrade(request.0, None) })?;
        Ok(Self { socket, _connection: connection, _session: session })
    }
    fn send(&self, value: &Value) -> Result<()> {
        let bytes = serde_json::to_vec(value).map_err(|_| Failure::Failed)?;
        let code = unsafe { WinHttpWebSocketSend(self.socket.0, WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE, Some(&bytes)) };
        if code == 0 {
            Ok(())
        } else {
            Err(Failure::Failed)
        }
    }
    fn receive(&self) -> Result<Value> {
        let mut all = vec![];
        loop {
            let mut buffer = [0u8; 8192];
            let mut count = 0;
            let mut kind = WINHTTP_WEB_SOCKET_BUFFER_TYPE::default();
            let code = unsafe { WinHttpWebSocketReceive(self.socket.0, buffer.as_mut_ptr().cast(), buffer.len() as u32, &mut count, &mut kind) };
            if code != 0 || !matches!(kind, WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE | WINHTTP_WEB_SOCKET_UTF8_FRAGMENT_BUFFER_TYPE) {
                return Err(Failure::Failed);
            }
            all.extend_from_slice(&buffer[..count as usize]);
            if all.len() > 256 * 1024 {
                return Err(Failure::Failed);
            }
            if kind == WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE {
                return serde_json::from_slice(&all).map_err(|_| Failure::Failed);
            }
        }
    }
    fn query(&self) -> Result<Snapshot> {
        self.send(&json!({"id":1,"method":"Runtime.evaluate","params":{"expression":chatgpt::query_script(),"awaitPromise":true,"returnByValue":true,"timeout":27000}}))?;
        for _ in 0..100 {
            let response = self.receive()?;
            if response.get("id").and_then(Value::as_i64) != Some(1) {
                continue;
            }
            let value = response.pointer("/result/result/value").ok_or(Failure::Failed)?;
            if let Some(error) = value.get("error").and_then(Value::as_str) {
                return Err(match error {
                    "login" => Failure::Login,
                    "unavailable" => Failure::Unavailable,
                    _ => Failure::Failed,
                });
            }
            let bytes = serde_json::to_vec(value.get("snapshot").ok_or(Failure::Failed)?).map_err(|_| Failure::Failed)?;
            return Snapshot::read(&bytes, now()).ok_or(Failure::Failed);
        }
        Err(Failure::Failed)
    }
}
struct Browser {
    child: Child,
    socket: Option<Socket>,
    control: Option<Socket>,
}
impl Drop for Browser {
    fn drop(&mut self) {
        if let Some(socket) = self.control.as_ref().or(self.socket.as_ref()) {
            let _ = socket.send(&json!({"id":2,"method":"Browser.close"}));
        }
        for _ in 0..30 {
            if self.child.try_wait().ok().flatten().is_some() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
fn fetch(visible: bool) -> Result<Snapshot> {
    let _lock = Lock::take()?;
    if visible {
        status_write("busy");
    }
    let exe = edge()?;
    let profile = profile()?;
    std::fs::create_dir_all(&profile).map_err(|_| Failure::Failed)?;
    let port_file = profile.join("DevToolsActivePort");
    // Close a leftover browser from this dedicated profile, using its unguessable browser path.
    if let Some((port, path)) = std::fs::read_to_string(&port_file).ok().and_then(|s| chatgpt::active_port(&s)) {
        if let Ok(old) = Socket::open(port, &path) {
            let _ = old.send(&json!({"id":2,"method":"Browser.close"}));
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    let _ = std::fs::remove_file(&port_file);
    let _ = std::fs::write(profile.join("last-attempt"), b"1");
    let mut command = Command::new(exe);
    command.arg(format!("--user-data-dir={}", profile.display())).args([
        "--remote-debugging-port=0",
        "--remote-debugging-address=127.0.0.1",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-background-mode",
        "--mute-audio",
    ]);
    if visible {
        command.arg("--app=https://chatgpt.com/");
    } else {
        command.args(["--headless=new", "https://chatgpt.com/"]);
    }
    let child = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).spawn().map_err(|_| Failure::Failed)?;
    let mut browser = Browser { child, socket: None, control: None };
    let deadline = Instant::now() + Duration::from_secs(if visible { 900 } else { 45 });
    loop {
        if Instant::now() > deadline {
            return Err(Failure::Login);
        }
        if browser.child.try_wait().map_err(|_| Failure::Failed)?.is_some() {
            return Err(Failure::Cancelled);
        }
        let connection = std::fs::read_to_string(&port_file).ok().and_then(|s| chatgpt::active_port(&s));
        if let Some((port, control)) = connection {
            if browser.control.is_none() {
                browser.control = Socket::open(port, &control).ok();
            }
            if let Ok(list) = targets(port) {
                if let Some(url) = list
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|v| v.get("type").and_then(Value::as_str) == Some("page") && v.get("url").and_then(Value::as_str).is_some_and(chatgpt::chatgpt_page))
                    .find_map(|v| v.get("webSocketDebuggerUrl").and_then(Value::as_str))
                {
                    if let Some(path) = chatgpt::debugger_path(url, port) {
                        if let Ok(socket) = Socket::open(port, path) {
                            browser.socket = Some(socket);
                            let answer = browser.socket.as_ref().unwrap().query();
                            match answer {
                                Ok(snapshot) => return Ok(snapshot),
                                Err(Failure::Unavailable) => return Err(Failure::Unavailable),
                                Err(e) if !visible => return Err(e),
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_secs(if visible { 3 } else { 1 }));
    }
}
fn refresh(visible: bool) -> Result<()> {
    let result = fetch(visible).and_then(|snapshot| {
        let dir = root().ok_or(Failure::Failed)?;
        store::save(&dir.join("chatgpt-usage.json"), &snapshot).map_err(|_| Failure::Failed)?;
        store::write_atomic(&profile()?.join("connected"), b"1").map_err(|_| Failure::Failed)?;
        status_write("connected");
        Ok(())
    });
    if let Err(error) = &result {
        if !matches!(error, Failure::Busy) {
            status_write(error.code());
            if !visible && matches!(error, Failure::Login | Failure::Unavailable | Failure::MissingEdge) {
                if let Ok(profile) = profile() {
                    let _ = std::fs::remove_file(profile.join("connected"));
                }
            }
        }
    }
    result
}
pub fn login() -> Result<()> {
    refresh(true)
}
pub fn update_if_due() {
    let Ok(profile) = profile() else { return };
    if !profile.join("connected").is_file() {
        return;
    }
    let due = profile.join("last-attempt");
    if due.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t.as_secs() < 290) {
        return;
    }
    let _ = std::fs::write(due, b"1");
    let _ = refresh(false);
}
