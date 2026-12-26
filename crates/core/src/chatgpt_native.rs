//! Chromium native messaging host. One bounded JSON frame in, one acknowledgement out.
use crate::{
    chatgpt::{Snapshot, MAX_BYTES},
    store,
};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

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
pub const ORIGIN: &str = include_str!("../../../integrations/chatgpt/origin.txt");

/// Used by the same smooth.exe when Chromium invokes it as a native messaging host.
pub fn serve(origin: &str) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs() as i64);
    let directory = std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Smooth"));
    let _ = exchange(origin, directory.as_deref(), now, io::stdin().lock(), io::stdout().lock());
}
fn exchange(origin: &str, directory: Option<&Path>, now: i64, input: impl Read, mut output: impl Write) -> io::Result<()> {
    let result = (|| -> io::Result<()> {
        if origin != ORIGIN.trim() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let dir = directory.ok_or(io::ErrorKind::NotFound)?;
        let snapshot = receive(input, now)?;
        store::save(&dir.join("chatgpt-usage.json"), &snapshot)
    })();
    let response: &[u8] = if result.is_ok() { br#"{"ok":true}"# } else { br#"{"ok":false}"# };
    output.write_all(&(response.len() as u32).to_le_bytes())?;
    output.write_all(response)?;
    output.flush()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn origin_check_and_framed_reply_preserve_the_snapshot_only() {
        let directory = std::env::temp_dir().join(format!("smooth-native-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let json = br#"{"version":1,"captured_at":100,"windows":[{"label":"","used_percent":12,"reset_at":1000,"seconds":18000}]}"#;
        let mut input = (json.len() as u32).to_le_bytes().to_vec();
        input.extend_from_slice(json);
        let mut output = vec![];
        exchange("chrome-extension://unapproved/", Some(&directory), 100, input.as_slice(), &mut output).unwrap();
        assert_eq!(&output[4..], br#"{"ok":false}"#);
        assert!(!directory.exists());
        output.clear();
        exchange(ORIGIN.trim(), Some(&directory), 100, input.as_slice(), &mut output).unwrap();
        assert_eq!(u32::from_le_bytes(output[..4].try_into().unwrap()) as usize, output.len() - 4);
        assert_eq!(&output[4..], br#"{"ok":true}"#);
        let saved = std::fs::read(directory.join("chatgpt-usage.json")).unwrap();
        assert_eq!(Snapshot::read(&saved, 100).unwrap().plan().windows[0].used, 12.0);
        std::fs::remove_dir_all(directory).unwrap();
    }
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
