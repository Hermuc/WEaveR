//! Persistent sync state: what has already been copied to the phone.
//!
//! The file lives in the sync data directory and is compatible with the old
//! previous engine shape (unknown fields are ignored), so an existing state file keeps
//! already-copied videos from being sent again.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncState {
    pub version: u32,
    pub items: BTreeMap<String, SyncedItem>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncedItem {
    pub remote_name: String,
    pub size: u64,
    pub mtime: u64,
    pub synced_at: String,
}

impl SyncState {
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|error| {
                log::warn!("[sync] state file is damaged ({error}); starting empty");
                SyncState::default()
            }),
            Err(_) => SyncState::default(),
        }
    }

    pub fn save(&self, path: &Path) {
        let Some(parent) = path.parent() else {
            return;
        };
        if std::fs::create_dir_all(parent).is_err() {
            return;
        }
        let Ok(text) = serde_json::to_string_pretty(self) else {
            return;
        };
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }

    /// A workshop title can change while the media file stays identical.
    /// Treat the item as synced when the id and byte size match, even if the
    /// remote name recorded by an older build differs; otherwise the engine
    /// would re-push multi-gigabyte wallpapers after a cosmetic title edit.
    pub fn needs_sync(&self, id: &str, _remote_name: &str, size: u64) -> bool {
        match self.items.get(id) {
            None => true,
            Some(item) => item.size != size,
        }
    }

    pub fn mark(&mut self, id: &str, remote_name: &str, size: u64, mtime: u64) {
        self.version = 1;
        self.items.insert(
            id.to_string(),
            SyncedItem {
                remote_name: remote_name.to_string(),
                size,
                mtime,
                synced_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            },
        );
    }

    pub fn retain_ids(&mut self, alive: &[String]) {
        let alive: HashSet<&str> = alive.iter().map(String::as_str).collect();
        self.items.retain(|id, _| alive.contains(id.as_str()));
    }
}

pub fn state_path(data_dir: &Path) -> PathBuf {
    data_dir.join("sync-state.json")
}

pub fn mtime_secs(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_sync_detects_new_size_or_name() {
        let mut state = SyncState::default();
        assert!(state.needs_sync("1", "a.mp4", 10));
        state.mark("1", "a.mp4", 10, 0);
        assert!(!state.needs_sync("1", "a.mp4", 10));
        assert!(!state.needs_sync("1", "renamed.mp4", 10));
        assert!(state.needs_sync("1", "a.mp4", 11));
    }

    #[test]
    fn round_trips_and_accepts_extra_legacy_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sync-state.json");
        std::fs::write(
            &path,
            r#"{"version":1,"items":{"1":{"remote_name":"a.mp4","size":10,"mtime":0,"synced_at":"x","via":"adb"}}}"#,
        )
        .unwrap();
        let state = SyncState::load(&path);
        assert!(!state.needs_sync("1", "a.mp4", 10));
        state.save(&path);
        let again = SyncState::load(&path);
        assert_eq!(again.items.len(), 1);
    }
}
