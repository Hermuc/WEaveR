//! Compatibility helpers for the previous product name.
//!
//! This is the single place where the old name is intentionally retained:
//! it is needed to find the old app-data directory, the old video-cache
//! environment variable and the old PBKDF2 salt used by already-saved
//! accounts. New code never uses these names directly.

use std::path::Path;

/// Old Windows/macOS/Linux app-data directory name.
pub const LEGACY_DATA_DIR_NAME: &str = "WEave";
/// Old dot-directory name used when no platform data directory exists.
pub const LEGACY_HOME_DIR_NAME: &str = ".weave";
/// Salt used by credentials saved before the rename. Kept byte-for-byte so
/// existing accounts can be decrypted and re-encrypted with the new salt.
pub const LEGACY_SALT: &[u8] = b"WEave_Salt_2026_v1";
/// Old override variable for the video chunk cache.
pub const LEGACY_VIDEO_CACHE_ENV: &str = "WEAVE_VIDEO_CACHE_DIR";

/// Move the old app-data directory to the new one on first launch.
///
/// A rename is preferred (same volume, atomic, preserves WebView2 profiles and
/// plugins). If it fails, a shallow recursive copy is attempted; any failure
/// is logged and the app starts with a fresh directory rather than deleting
/// the old data.
pub fn migrate_app_data_dir(current: &Path, legacy: &Path) {
    if current.exists() || !legacy.exists() {
        return;
    }
    if std::fs::rename(legacy, current).is_ok() {
        log::info!(
            "[legacy] migrated app data {} -> {}",
            legacy.display(),
            current.display()
        );
        return;
    }
    match copy_dir(legacy, current) {
        Ok(()) => log::info!(
            "[legacy] copied app data {} -> {}",
            legacy.display(),
            current.display()
        ),
        Err(error) => log::warn!(
            "[legacy] could not migrate app data {} -> {}: {error}",
            legacy.display(),
            current.display()
        ),
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        let metadata = entry.metadata()?;
        if metadata.is_dir() {
            copy_dir(&source, &target)?;
        } else if metadata.is_file() {
            std::fs::copy(&source, &target)?;
        }
    }
    Ok(())
}
