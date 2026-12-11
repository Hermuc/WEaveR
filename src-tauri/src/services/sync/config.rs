//! Sync configuration stored under the "sync" key of settings.json.
//!
//! The previous engine shape was a nested AppConfig (general, filter,
//! target, transport). load() reads that shape once and maps it to the new
//! flat config; the next save writes the flat shape. Existing target folders
//! and the old sync state file are preserved so already-copied videos are not
//! re-sent.

use serde::{Deserialize, Serialize};

use crate::config::SettingsService;

pub const SETTINGS_KEY: &str = "sync";
pub const DEFAULT_REMOTE_DIR: &str = "/sdcard/.WEFT";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncConfig {
    /// Start the sync engine when WEFT launches.
    pub auto_start: bool,
    /// Minimum video size in MB; 0 = no lower bound.
    pub min_mb: f64,
    /// Maximum video size in MB; 0 = no upper bound.
    pub max_mb: f64,
    /// Phone-side destination directory (Android absolute path).
    pub remote_dir: String,
    /// Optional adb.exe path; empty = resolve from PATH / app data tools.
    pub adb_path: String,
    /// Device and workshop polling interval in seconds.
    pub poll_secs: u64,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            auto_start: true,
            min_mb: 5.0,
            max_mb: 0.0,
            remote_dir: DEFAULT_REMOTE_DIR.to_string(),
            adb_path: String::new(),
            poll_secs: 3,
        }
    }
}

impl SyncConfig {
    pub fn min_bytes(&self) -> u64 {
        (self.min_mb.max(0.0) * 1_048_576.0) as u64
    }

    pub fn max_bytes(&self) -> u64 {
        if self.max_mb <= 0.0 {
            u64::MAX
        } else {
            (self.max_mb * 1_048_576.0) as u64
        }
    }
}

fn as_bool(value: Option<&serde_json::Value>) -> Option<bool> {
    value.and_then(|v| v.as_bool())
}

fn as_f64(value: Option<&serde_json::Value>) -> Option<f64> {
    value.and_then(|v| v.as_f64()).filter(|v| v.is_finite())
}

fn as_string(value: Option<&serde_json::Value>) -> Option<String> {
    value
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
}

pub fn load(settings: &SettingsService) -> SyncConfig {
    let mut cfg = SyncConfig::default();
    let Some(raw) = settings.get(SETTINGS_KEY) else {
        return cfg;
    };

    if let Some(value) = as_bool(raw.get("auto_start")) {
        cfg.auto_start = value;
    }
    if let Some(value) = as_f64(raw.get("min_mb")) {
        cfg.min_mb = value.max(0.0);
    }
    if let Some(value) = as_f64(raw.get("max_mb")) {
        cfg.max_mb = value.max(0.0);
    }
    if let Some(value) = as_string(raw.get("remote_dir")) {
        cfg.remote_dir = value;
    }
    if let Some(value) = as_string(raw.get("adb_path")) {
        cfg.adb_path = value;
    }
    if let Some(value) = raw.get("poll_secs").and_then(|v| v.as_u64()) {
        cfg.poll_secs = value.max(1);
    }

    // Legacy nested shape: general.sync_on_start / filter / target.remote_dir.
    if let Some(general) = raw.get("general") {
        if let Some(value) = as_bool(general.get("sync_on_start")) {
            cfg.auto_start = value;
        }
    }
    if let Some(filter) = raw.get("filter") {
        if let Some(value) = as_f64(filter.get("min_mb")) {
            cfg.min_mb = value.max(0.0);
        }
        if let Some(value) = as_f64(filter.get("max_mb")) {
            cfg.max_mb = value.max(0.0);
        }
    }
    if let Some(target) = raw.get("target") {
        if let Some(value) = as_string(target.get("remote_dir")) {
            cfg.remote_dir = value;
        }
    }
    if let Some(transport) = raw.get("transport") {
        if let Some(value) = as_string(transport.get("adb_path")) {
            cfg.adb_path = value;
        }
    }

    cfg.min_mb = cfg.min_mb.max(0.0);
    cfg.max_mb = cfg.max_mb.max(0.0);
    if cfg.remote_dir.trim().is_empty() {
        cfg.remote_dir = DEFAULT_REMOTE_DIR.to_string();
    }
    cfg.poll_secs = cfg.poll_secs.max(1);
    cfg
}

pub fn save(settings: &SettingsService, config: &SyncConfig) -> anyhow::Result<()> {
    settings.set(SETTINGS_KEY, serde_json::to_value(config)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn service_with(json: &str) -> SettingsService {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut file = std::fs::File::create(&path).unwrap();
        file.write_all(json.as_bytes()).unwrap();
        SettingsService::load(&path).unwrap()
    }

    #[test]
    fn maps_the_legacy_nested_shape() {
        let settings = service_with(
            r#"{
              "sync": {
                "general": { "sync_on_start": false },
                "filter": { "min_mb": 12.5, "max_mb": 300 },
                "target": { "remote_dir": "/sdcard/.WE" },
                "transport": { "adb_path": "C:/adb.exe" }
              }
            }"#,
        );
        let cfg = load(&settings);
        assert!(!cfg.auto_start);
        assert_eq!(cfg.min_mb, 12.5);
        assert_eq!(cfg.max_mb, 300.0);
        assert_eq!(cfg.remote_dir, "/sdcard/.WE");
        assert_eq!(cfg.adb_path, "C:/adb.exe");
    }

    #[test]
    fn defaults_are_used_when_no_sync_key_exists() {
        let settings = service_with("{}");
        let cfg = load(&settings);
        assert!(cfg.auto_start);
        assert_eq!(cfg.min_mb, 5.0);
        assert_eq!(cfg.max_mb, 0.0);
        assert_eq!(cfg.remote_dir, DEFAULT_REMOTE_DIR);
    }
}
