//! Settings service for application configuration.

use std::fs;
use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{deep_merge, remove_value, resolve_value, set_value};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WindowGeometry {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_maximized: bool,
}

pub struct SettingsService {
    pub path: PathBuf,
    data: Mutex<Value>,
}

impl SettingsService {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        log::info!("Loading settings from: {}", path.display());
        let data = match fs::read_to_string(path) {
            Ok(raw) => {
                log::debug!("Settings file found, parsing JSON");
                serde_json::from_str::<Value>(&raw).unwrap_or_else(|e| {
                    log::warn!("Failed to parse settings JSON: {}, using defaults", e);
                    default_settings()
                })
            }
            Err(e) => {
                log::info!("Settings file not found ({}), using defaults", e);
                default_settings()
            }
        };
        let merged = deep_merge(default_settings(), data);
        log::info!("Settings loaded successfully");
        Ok(Self {
            path: path.to_path_buf(),
            data: Mutex::new(merged),
        })
    }

    pub fn snapshot(&self) -> Value {
        self.data.lock().clone()
    }

    pub fn save(&self) -> anyhow::Result<()> {
        log::debug!("Saving settings to: {}", self.path.display());
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).ok();
        }
        let raw = serde_json::to_string_pretty(&*self.data.lock())?;
        fs::write(&self.path, &raw).map_err(|e| {
            log::error!("Failed to save settings: {}", e);
            e
        })?;
        log::debug!("Settings saved successfully");
        Ok(())
    }

    pub fn get(&self, path: &str) -> Option<Value> {
        resolve_value(&self.data.lock(), normalize_settings_path(path)).cloned()
    }

    pub fn set(&self, path: &str, value: Value) -> anyhow::Result<()> {
        log::debug!("Setting config value: {} = {:?}", path, value);
        {
            let mut guard = self.data.lock();
            set_value(&mut guard, normalize_settings_path(path), value);
        }
        self.save()
    }

    pub fn remove(&self, path: &str) -> anyhow::Result<()> {
        {
            let mut guard = self.data.lock();
            remove_value(&mut guard, normalize_settings_path(path));
        }
        self.save()
    }

    // --- convenience getters ---

    pub fn get_directory(&self) -> Option<String> {
        self.get("system.directory")
            .and_then(|v| v.as_str().map(ToString::to_string))
            .filter(|s| !s.is_empty())
    }

    pub fn set_directory(&self, value: &str) {
        self.set("system.directory", Value::String(value.to_string()))
            .ok();
    }

    pub fn get_language(&self) -> String {
        self.get("general.appearance.language")
            .and_then(|v| v.as_str().map(ToString::to_string))
            .unwrap_or_else(|| "en".to_string())
    }

    pub fn set_language(&self, value: &str) {
        self.set(
            "general.appearance.language",
            Value::String(value.to_string()),
        )
        .ok();
    }

    pub fn get_theme(&self) -> String {
        self.get("general.appearance.theme")
            .and_then(|v| v.as_str().map(ToString::to_string))
            .unwrap_or_else(|| "dark".to_string())
    }

    pub fn get_account_number(&self) -> u32 {
        self.get("account.account.account_number")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32
    }

    pub fn set_account_number(&self, value: u32) {
        self.set(
            "account.account.account_number",
            Value::Number(value.into()),
        )
        .ok();
    }

    pub fn get_infinite_retry_accounts(&self) -> bool {
        self.get("account.account.infinite_retry_accounts")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    pub fn set_infinite_retry_accounts(&self, value: bool) {
        self.set(
            "account.account.infinite_retry_accounts",
            Value::Bool(value),
        )
        .ok();
    }

    pub fn set_window_geometry(&self, geom: WindowGeometry) {
        if !self.get_save_window_state() {
            return;
        }
        if let Ok(value) = serde_json::to_value(geom) {
            self.set("general.behavior.window_geometry", value).ok();
        }
    }

    pub fn get_save_window_state(&self) -> bool {
        self.get("general.behavior.save_window_state")
            .and_then(|v| v.as_bool())
            .unwrap_or(true)
    }

    pub fn get_skip_version(&self) -> String {
        self.get("general.behavior.skip_version")
            .and_then(|v| v.as_str().map(ToString::to_string))
            .unwrap_or_default()
    }

    /// Whether every launch should remove Workshop folders whose Steam
    /// subscription is gone. Off by default: deleting wallpapers is never
    /// something the app should start doing until the user asks for it.
    pub fn get_auto_clean_unsubscribed(&self) -> bool {
        self.get(crate::config::KEY_AUTO_CLEAN_UNSUBSCRIBED)
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }
}

pub(crate) fn normalize_settings_path(path: &str) -> &str {
    path.strip_prefix("settings.").unwrap_or(path)
}

fn default_settings() -> Value {
    json!({
        "system": {
            "directory": ""
        },
        "account": {
            "account": {
                "account_number": 0,
                "infinite_retry_accounts": false
            },
            // Whether the startup flow may sign in with the saved credentials.
            // Set to `false` by an explicit sign-out so the next launch does not
            // immediately log the user back in; restored to `true` by any
            // successful sign-in. Defaults to `true` to preserve "stay signed in".
            "auto_login": true
        },
        "general": {
            "appearance": {
                "theme": "dark",
                "accent": "indigo"
            },
            "behavior": {
                "minimize_on_apply": false,
                "preload_next_page": true,
                "auto_check_updates": true,
                "auto_apply_last_downloaded": false,
                // Opt-in startup sweep for Workshop folders Steam no longer
                // subscribes to. Read by services::installed_cleanup.
                "auto_clean_unsubscribed": false,
                // Whether the Installed view lists Wallpaper Engine's bundled
                // sample projects. Off by default: those folders belong to
                // Steam and reappear on update, so the UI hides them instead
                // of pretending they can be deleted.
                "show_builtin_wallpapers": false,
                "skip_version": "",
                "save_window_state": true,
                "show_active_filters": false,
                "window_geometry": {
                    "x": -1,
                    "y": -1,
                    "width": 1280,
                    "height": 800,
                    "is_maximized": false
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_the_settings_prefix() {
        assert_eq!(normalize_settings_path("settings.general"), "general");
        assert_eq!(
            normalize_settings_path("settings.general.appearance.theme"),
            "general.appearance.theme"
        );
    }

    #[test]
    fn leaves_an_unprefixed_path_alone() {
        assert_eq!(normalize_settings_path("general.theme"), "general.theme");
        assert_eq!(normalize_settings_path(""), "");
    }

    #[test]
    fn only_one_leading_prefix_is_removed() {
        // A path that itself starts with "settings." after the first strip keeps
        // the second occurrence.
        assert_eq!(normalize_settings_path("settings.settings.x"), "settings.x");
    }

    #[test]
    fn auto_login_defaults_to_true() {
        // "Stay signed in" is the shipped default; only an explicit sign-out
        // flips it to false. Resolve through the SHARED constant so a typo in
        // either the default JSON or the constant fails here instead of
        // silently disabling auto-login at runtime.
        let defaults = default_settings();
        let value = resolve_value(&defaults, crate::config::KEY_ACCOUNT_AUTO_LOGIN);
        assert_eq!(value, Some(&Value::Bool(true)));
    }

    #[test]
    fn signout_flag_can_be_set_and_read_back() {
        let service = SettingsService {
            path: std::env::temp_dir().join("weave_auto_login_test.json"),
            data: Mutex::new(default_settings()),
        };
        let key = crate::config::KEY_ACCOUNT_AUTO_LOGIN;
        service
            .set(key, Value::Bool(false))
            .expect("set should succeed");
        assert_eq!(service.get(key), Some(Value::Bool(false)));
        // And it flips back on a successful sign-in.
        service
            .set(key, Value::Bool(true))
            .expect("set should succeed");
        assert_eq!(service.get(key), Some(Value::Bool(true)));
    }

    #[test]
    fn show_builtin_wallpapers_defaults_to_false() {
        let defaults = default_settings();
        let value = resolve_value(&defaults, crate::config::KEY_SHOW_BUILTIN_WALLPAPERS);
        assert_eq!(value, Some(&Value::Bool(false)));
    }

    #[test]
    fn auto_clean_unsubscribed_defaults_to_false() {
        let defaults = default_settings();
        let value = resolve_value(&defaults, crate::config::KEY_AUTO_CLEAN_UNSUBSCRIBED);
        assert_eq!(value, Some(&Value::Bool(false)));
    }

    #[test]
    fn auto_clean_unsubscribed_round_trips() {
        let service = SettingsService {
            path: std::env::temp_dir().join("weave_auto_clean_test.json"),
            data: Mutex::new(default_settings()),
        };
        let key = crate::config::KEY_AUTO_CLEAN_UNSUBSCRIBED;
        assert!(!service.get_auto_clean_unsubscribed());
        service
            .set(key, Value::Bool(true))
            .expect("set should succeed");
        assert!(service.get_auto_clean_unsubscribed());
        service
            .set(key, Value::Bool(false))
            .expect("set should succeed");
        assert!(!service.get_auto_clean_unsubscribed());
    }
}
