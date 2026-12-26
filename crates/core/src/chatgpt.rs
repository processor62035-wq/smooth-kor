//! Only numerical snapshots cross the browser/native boundary. Authentication stays in the browser.
use crate::usage::{Plan, Window};
use serde::{Deserialize, Serialize};

pub const MAX_BYTES: usize = 32 * 1024;
pub const MAX_AGE: i64 = 30 * 60;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub version: u8,
    pub captured_at: i64,
    pub windows: Vec<Limit>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Limit {
    pub label: String,
    pub used_percent: f32,
    pub reset_at: i64,
    pub seconds: i64,
}
impl Snapshot {
    pub fn read(json: &[u8], now: i64) -> Option<Self> {
        if json.len() > MAX_BYTES {
            return None;
        }
        let snapshot: Self = serde_json::from_slice(json).ok()?;
        if snapshot.version != 1 || snapshot.captured_at < now - MAX_AGE || snapshot.captured_at > now + 120 || snapshot.windows.is_empty() || snapshot.windows.len() > 16 {
            return None;
        }
        for w in &snapshot.windows {
            if !w.used_percent.is_finite()
                || !(0.0..=100.0).contains(&w.used_percent)
                || !(1..=366 * 86400).contains(&w.seconds)
                || w.reset_at <= 0
                || w.reset_at > now + 366 * 86400
                || w.label.len() > 120
                || w.label.chars().any(char::is_control)
            {
                return None;
            }
        }
        Some(snapshot)
    }
    pub fn plan(&self) -> Plan {
        Plan {
            id: "chatgpt-web".into(),
            name: "ChatGPT".into(),
            maker: "ChatGPT".into(),
            seen: self.captured_at,
            spare: 0,
            windows: self.windows.iter().map(|w| Window { label: w.label.clone(), used: w.used_percent, resets_at: w.reset_at, length: w.seconds }).collect(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> serde_json::Value {
        serde_json::json!({"version":1,"captured_at":100000,"windows":[
            {"label":"","used_percent":37.5,"reset_at":110000,"seconds":18000},
            {"label":"GPT model","used_percent":80,"reset_at":604800,"seconds":604800}]})
    }
    #[test]
    fn real_percentages_and_reset_times_are_preserved() {
        let plan = Snapshot::read(sample().to_string().as_bytes(), 100010).unwrap().plan();
        assert_eq!(plan.windows[0].used, 37.5);
        assert_eq!(plan.windows[1].label, "GPT model");
        assert_eq!(plan.windows[1].resets_at, 604800);
    }
    #[test]
    fn stale_missing_and_out_of_range_values_are_not_zero_usage() {
        assert!(Snapshot::read(sample().to_string().as_bytes(), 102000).is_none());
        for (key, val) in [("used_percent", serde_json::json!(101)), ("reset_at", serde_json::json!(null)), ("seconds", serde_json::json!(0))] {
            let mut v = sample();
            v["windows"][0][key] = val;
            assert!(Snapshot::read(v.to_string().as_bytes(), 100000).is_none());
        }
        let mut v = sample();
        v["windows"] = serde_json::json!([]);
        assert!(Snapshot::read(v.to_string().as_bytes(), 100000).is_none());
    }
    #[test]
    fn credentials_cannot_be_persisted() {
        let mut v = sample();
        v["accessToken"] = "should never cross this boundary".into();
        assert!(Snapshot::read(v.to_string().as_bytes(), 100000).is_none());
        let mut v = sample();
        v["windows"][0]["cookie"] = "unexpected".into();
        assert!(Snapshot::read(v.to_string().as_bytes(), 100000).is_none());
    }
}
