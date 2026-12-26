//! Chromium native messaging host. One bounded JSON frame in, one acknowledgement out.
use smooth_core::{
    chatgpt::{Snapshot, MAX_BYTES},
    store,
};
use std::io::{self, Read, Write};
use std::path::PathBuf;

fn receive(mut input: impl Read, now: i64) -> io::Result<Snapshot> {
    let mut length = [0; 4];
    input.read_exact(&mut length)?;
    let size = u32::from_le_bytes(length) as usize;
    if size == 0 || size > MAX_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut bytes = vec![0; size];
    input.read_exact(&mut bytes)?;
    Snapshot::read(&bytes, now).ok_or(io::ErrorKind::InvalidData.into())
}
fn run() -> io::Result<()> {
    // Match the public extension key in the installer and browser manifest.
    let origin = include_str!("../../../../integrations/chatgpt/origin.txt").trim();
    if std::env::args().nth(1).as_deref() != Some(origin) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(io::Error::other)?.as_secs() as i64;
    let snapshot = receive(io::stdin().lock(), now)?;
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?).join("Smooth");
    store::save(&dir.join("chatgpt-usage.json"), &snapshot)
}
fn main() {
    let response: &[u8] = if run().is_ok() { br#"{"ok":true}"# } else { br#"{"ok":false}"# };
    let mut out = io::stdout().lock();
    let _ = out.write_all(&(response.len() as u32).to_le_bytes()).and_then(|_| out.write_all(response)).and_then(|_| out.flush());
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_frames_and_incomplete_payloads() {
        assert!(receive(u32::MAX.to_le_bytes().as_slice(), 1).is_err());
        assert!(receive([10, 0, 0, 0, b'{'].as_slice(), 1).is_err());
        let json = br#"{"version":1,"captured_at":100,"windows":[{"label":"","used_percent":12,"reset_at":1000,"seconds":18000}]}"#;
        let mut input = (json.len() as u32).to_le_bytes().to_vec();
        input.extend_from_slice(json);
        assert_eq!(receive(input.as_slice(), 100).unwrap().plan().windows[0].used, 12.0);
    }
}
