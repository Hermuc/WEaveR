//! Configuration module split into settings and metadata services.

mod metadata;
mod settings;

#[cfg(test)]
mod tests;

use serde_json::{json, Value};

pub use metadata::MetadataService;
pub use settings::{SettingsService, WindowGeometry};

/// Config key: whether the startup flow may sign in with the saved credentials.
///
/// One definition for every reader/writer (sign-out disables it, any successful
/// sign-in re-enables it, bootstrap reads it). A bare string literal here used
/// to live in four places and could drift without any compile error - the same
/// class of silent mismatch that produced the sign-out bug.
/// The frontend counterpart lives in src/lib/config-keys.ts.
pub const KEY_ACCOUNT_AUTO_LOGIN: &str = "account.auto_login";

/// Config key: whether every launch should sweep Wallpaper Engine Workshop
/// folders whose Steam subscription is gone (see `services::installed_cleanup`).
///
/// Written by the switch on the Installed page and read by the startup thread,
/// so both sides must agree on the exact path. The frontend counterpart lives
/// in src/lib/config-keys.ts.
pub const KEY_AUTO_CLEAN_UNSUBSCRIBED: &str = "general.behavior.auto_clean_unsubscribed";

/// Config key: whether the Installed view also lists Wallpaper Engine's
/// bundled sample projects (projects/defaultprojects).
///
/// Presentation-only. The directory belongs to Steam depot 431961 and is
/// restored on every update, so hiding those entries must never delete them.
/// The frontend counterpart lives in src/lib/config-keys.ts.
pub const KEY_SHOW_BUILTIN_WALLPAPERS: &str = "general.behavior.show_builtin_wallpapers";

// Shared utility functions
pub fn deep_merge(mut base: Value, override_val: Value) -> Value {
    match (&mut base, override_val) {
        (Value::Object(base_map), Value::Object(over_map)) => {
            for (key, over) in over_map {
                let entry = base_map.entry(key).or_insert(Value::Null);
                *entry = deep_merge(entry.clone(), over);
            }
            base
        }
        (_, other) => other,
    }
}

pub fn resolve_value<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    let mut current = root;
    for part in path.split('.') {
        current = current.get(part)?;
    }
    Some(current)
}

pub fn set_value(root: &mut Value, path: &str, value: Value) {
    let parts: Vec<&str> = path.split('.').collect();
    if parts.is_empty() {
        return;
    }

    let mut current = root;
    for (i, part) in parts.iter().enumerate() {
        let is_last = i == parts.len() - 1;
        if !current.is_object() {
            *current = json!({});
        }
        let map = current.as_object_mut().unwrap();
        if is_last {
            map.insert(part.to_string(), value);
            return;
        }
        current = map.entry(part.to_string()).or_insert_with(|| json!({}));
    }
}

pub fn remove_value(root: &mut Value, path: &str) {
    let parts: Vec<&str> = path.split('.').collect();
    if parts.is_empty() {
        return;
    }

    let mut current = root;
    for (i, part) in parts.iter().enumerate() {
        let is_last = i == parts.len() - 1;
        match current {
            Value::Object(map) => {
                if is_last {
                    map.remove(*part);
                    return;
                }
                match map.get_mut(*part) {
                    Some(next) => current = next,
                    None => return,
                }
            }
            _ => return,
        }
    }
}
