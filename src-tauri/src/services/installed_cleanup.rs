//! Startup sweep for Workshop wallpapers Steam no longer subscribes to.
//!
//! Steam keeps the content folder under
//! `<steamapps>/workshop/content/431960/<id>` after the user unsubscribes; it
//! only drops the bookkeeping in `appworkshop_431960.acf`. The installed scan
//! marks those folders as `is_residual`. When the user turns on the switch on
//! the Installed page, every launch moves them to the recycle bin.
//!
//! The sweep deliberately does not reuse the full installed scan: it only
//! needs ids and paths, so `residual_workshop_items` reads the ACF and lists
//! the content directories instead of re-parsing every project.json and
//! walking sizes that the Installed view already scans for the UI.
//!
//! Two rules keep this safe:
//!   * only folders the ACF reports as installed-without-subscription are
//!     considered;
//!   * the deletion policy re-reads the ACF right before each removal, so an
//!     item re-subscribed after the scan is refused, not deleted.
//!
//! The sweep runs on its own thread after a short delay so it never competes
//! with the first paint, and it takes no `WallpaperEngineClient` lock while
//! touching the disk.

use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::RwLock;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::app_state::AppState;
use crate::config::MetadataService;
use crate::services::workshop_delete::delete_workshop_folder;
use crate::we_client::WallpaperEngineClient;

/// Emitted to the webview after a sweep that changed something or failed.
/// Must stay byte-for-byte identical to `EVENTS.RESIDUAL_CLEANUP` on the
/// frontend (src/lib/events.ts).
pub const EVENT_RESIDUAL_CLEANUP: &str = "installed://residual-cleanup";

/// Give the main window time to paint before touching the disk. The sweep is
/// not latency-sensitive; finishing during this launch is enough.
const STARTUP_DELAY: std::time::Duration = std::time::Duration::from_secs(3);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CleanupFailure {
    pub pubfileid: String,
    pub error: String,
}

/// Outcome of one sweep. Serialized to the webview so the UI can refresh and
/// tell the user what happened without re-deriving it from the file list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CleanupReport {
    pub removed: Vec<String>,
    pub skipped_active: Vec<String>,
    /// Residual during the scan, but subscribed again before the delete.
    pub skipped_resubscribed: Vec<String>,
    pub failed: Vec<CleanupFailure>,
}

impl CleanupReport {
    /// True when the webview needs to hear about this sweep.
    pub fn changed(&self) -> bool {
        !self.removed.is_empty() || !self.failed.is_empty()
    }
}

/// Split residual folders into "safe to remove now" and "currently displayed"
/// (which must be left alone).
///
/// Pure so the policy is unit-testable without a Wallpaper Engine install.
pub fn select_cleanable<'a>(
    residuals: &'a [(String, PathBuf)],
    active_ids: &[String],
) -> (Vec<&'a (String, PathBuf)>, Vec<String>) {
    let mut candidates = Vec::new();
    let mut skipped_active = Vec::new();
    for item in residuals {
        if active_ids.iter().any(|id| id == &item.0) {
            skipped_active.push(item.0.clone());
            continue;
        }
        candidates.push(item);
    }
    (candidates, skipped_active)
}

/// Remove every residual Workshop folder that is safe to delete.
pub fn sweep(
    client: &RwLock<WallpaperEngineClient>,
    metadata: &RwLock<MetadataService>,
) -> CleanupReport {
    let residuals = WallpaperEngineClient::residual_workshop_items();
    let active = client.read().active_pubfileids();
    let (candidates, skipped_active) = select_cleanable(&residuals, &active);

    let mut report = CleanupReport {
        skipped_active,
        ..CleanupReport::default()
    };
    for (pubfileid, folder) in candidates {
        match delete_workshop_folder(folder, pubfileid, false) {
            Ok(()) => {
                log::info!("[cleanup] removed unsubscribed workshop item {pubfileid}");
                report.removed.push(pubfileid.clone());
            }
            Err(error) if error.starts_with("WORKSHOP_SUBSCRIBED:") => {
                // Re-subscribed between the scan and this delete. The
                // subscription policy refused, which is the correct answer.
                log::info!("[cleanup] {pubfileid} was re-subscribed; leaving it alone");
                report.skipped_resubscribed.push(pubfileid.clone());
            }
            Err(error) => {
                log::warn!(
                    "[cleanup] could not remove unsubscribed workshop item {pubfileid}: {error}"
                );
                report.failed.push(CleanupFailure {
                    pubfileid: pubfileid.clone(),
                    error,
                });
            }
        }
    }

    if !report.removed.is_empty() {
        // Stale metadata would otherwise resurrect the author/tags row if the
        // same id is ever installed again.
        metadata.read().remove_many(&report.removed);
        // The webview's bootstrap scan can overlap this sweep; dropping the
        // removed ids from whatever cache exists keeps `we_list_installed`
        // honest even if the cleanup event is missed.
        client.read().remove_from_installed_cache(&report.removed);
    }
    report
}

/// Background entry point called once from `lib.rs` setup.
pub fn spawn_startup_sweep(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(STARTUP_DELAY);

        let state = app.state::<Arc<AppState>>();
        let enabled = state.settings.read().get_auto_clean_unsubscribed();
        if !enabled {
            log::debug!("[cleanup] auto-clean unsubscribed is off; skipping startup sweep");
            return;
        }

        log::info!("[cleanup] auto-clean unsubscribed is on; starting startup sweep");
        let report = sweep(&state.we_client, &state.metadata);
        log::info!(
            "[cleanup] startup sweep finished: {} removed, {} skipped (active), {} skipped (resubscribed), {} failed",
            report.removed.len(),
            report.skipped_active.len(),
            report.skipped_resubscribed.len(),
            report.failed.len()
        );

        if report.changed() {
            let _ = app.emit(EVENT_RESIDUAL_CLEANUP, &report);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn residual(pubfileid: &str) -> (String, PathBuf) {
        (
            pubfileid.to_string(),
            PathBuf::from(format!("/mock/{pubfileid}")),
        )
    }

    #[test]
    fn every_non_active_residual_is_a_candidate() {
        let residuals = vec![residual("100"), residual("200")];
        let (candidates, skipped) = select_cleanable(&residuals, &[]);
        assert_eq!(
            candidates
                .iter()
                .map(|(id, _)| id.as_str())
                .collect::<Vec<_>>(),
            vec!["100", "200"]
        );
        assert!(skipped.is_empty());
    }

    #[test]
    fn skips_residuals_that_are_currently_displayed() {
        let residuals = vec![residual("100"), residual("200")];
        let active = vec!["100".to_string()];
        let (candidates, skipped) = select_cleanable(&residuals, &active);
        assert_eq!(
            candidates
                .iter()
                .map(|(id, _)| id.as_str())
                .collect::<Vec<_>>(),
            vec!["200"]
        );
        assert_eq!(skipped, vec!["100"]);
    }

    #[test]
    fn empty_report_does_not_need_a_webview_refresh() {
        assert!(!CleanupReport::default().changed());
        let report = CleanupReport {
            skipped_active: vec!["100".to_string()],
            ..CleanupReport::default()
        };
        assert!(!report.changed());
        let report = CleanupReport {
            removed: vec!["100".to_string()],
            ..CleanupReport::default()
        };
        assert!(report.changed());
    }
}
