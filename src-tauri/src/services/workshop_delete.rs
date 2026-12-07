//! Safe deletion policy for Steam-owned Workshop folders.
//!
//! A workshop folder under `<steamapps>/workshop/content/431960/<id>` belongs
//! to the Steam client, so WEaveR only removes one when Steam no longer has a
//! subscription record for it (an item can stay in `WorkshopItemsInstalled`
//! after the subscription is gone). Anything still subscribed requires an
//! explicit force confirmation from the user.
//!
//! Kept in the service layer rather than in `commands/we.rs` because the
//! startup sweep in `services::installed_cleanup` needs the exact same policy
//! without going through a Tauri command.
//!
//! Everything here assumes Windows path rules; the non-Windows branch is a
//! compile-only fallback because WEaveR ships on Windows.

use std::path::Path;

use crate::services::steam_acf::WorkshopAcf;

fn stringify<E: std::fmt::Display>(error: E) -> String {
    error.to_string()
}

/// Delete one Workshop folder with the residual/subscription policy:
///   * no subscription record -> residual, move to the recycle bin;
///   * still subscribed, but the caller passed force -> same, with a warning;
///   * still subscribed and no force -> refuse with WORKSHOP_SUBSCRIBED so the
///     UI can ask for an explicit confirmation.
pub fn delete_workshop_folder(folder: &Path, pubfileid: &str, force: bool) -> Result<(), String> {
    validate_workshop_folder(folder, pubfileid)?;
    let Some(content_dir) = folder.parent() else {
        return Err(format!("INVALID_PATH:{pubfileid}"));
    };
    let acf = WorkshopAcf::load_for_content_dir(content_dir);
    let residual = acf.is_residual(pubfileid);
    if !residual && !force {
        return Err(format!("WORKSHOP_SUBSCRIBED:{pubfileid}"));
    }
    if !residual {
        log::warn!("[delete] force-deleting subscribed workshop item {pubfileid}");
    }
    remove_folder_to_trash(folder).map_err(stringify)
}

/// Move a Workshop folder to the recycle bin so a mistaken delete is
/// recoverable.
#[cfg(target_os = "windows")]
fn remove_folder_to_trash(folder: &Path) -> anyhow::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{BOOL, HWND};
    use windows::Win32::UI::Shell::{
        SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE,
        SHFILEOPSTRUCTW,
    };

    if !folder.exists() {
        return Ok(());
    }
    // SHFileOperation expects a double-NUL-terminated path.
    let mut path: Vec<u16> = folder.as_os_str().encode_wide().collect();
    path.push(0);
    path.push(0);
    let mut operation = SHFILEOPSTRUCTW {
        hwnd: HWND(std::ptr::null_mut()),
        wFunc: FO_DELETE,
        pFrom: PCWSTR(path.as_ptr()),
        pTo: PCWSTR::null(),
        fFlags: (FOF_ALLOWUNDO.0 | FOF_NOCONFIRMATION.0 | FOF_SILENT.0 | FOF_NOERRORUI.0) as u16,
        fAnyOperationsAborted: BOOL(0),
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: PCWSTR::null(),
    };
    let result = unsafe { SHFileOperationW(&mut operation) };
    if result != 0 {
        return Err(anyhow::anyhow!(
            "SHFileOperationW failed with code {result}"
        ));
    }
    if operation.fAnyOperationsAborted.as_bool() {
        return Err(anyhow::anyhow!("recycle operation was aborted"));
    }
    Ok(())
}

/// Non-Windows fallback: there is no portable recycle-bin API wired up yet.
/// WEaveR ships on Windows; this branch only keeps the code compiling.
#[cfg(not(target_os = "windows"))]
fn remove_folder_to_trash(folder: &Path) -> anyhow::Result<()> {
    if folder.exists() {
        std::fs::remove_dir_all(folder)?;
    }
    Ok(())
}

/// Only allow the exact Steam Workshop layout:
/// <steamapps>/workshop/content/431960/<digits>. This is the path-safety gate
/// for the one place where WEaveR deletes a Steam-owned folder.
pub fn validate_workshop_folder(folder: &Path, pubfileid: &str) -> Result<(), String> {
    if pubfileid.is_empty() || !pubfileid.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("INVALID_PATH:{pubfileid}"));
    }
    let name = folder
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    if name != pubfileid {
        return Err(format!("INVALID_PATH:{pubfileid}"));
    }
    let parent = folder.parent();
    let app_dir = parent.and_then(|p| p.file_name()).and_then(|n| n.to_str());
    let content = parent
        .and_then(|p| p.parent())
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str());
    let workshop = parent
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str());
    if app_dir != Some("431960") || content != Some("content") || workshop != Some("workshop") {
        return Err(format!("INVALID_PATH:{pubfileid}"));
    }
    let meta = std::fs::symlink_metadata(folder).map_err(stringify)?;
    if meta.file_type().is_symlink() {
        return Err(format!("INVALID_PATH:{pubfileid}"));
    }
    Ok(())
}
