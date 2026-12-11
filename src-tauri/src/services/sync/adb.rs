//! Thin, testable wrapper around the adb executable.
//!
//! The sync engine only needs device discovery, directory creation, a remote
//! size probe (skip already-copied files), push with progress, and rename /
//! remove for the .part handshake.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::core::platform::hide_console_window;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdbDevice {
    pub serial: String,
    pub model: String,
}

/// Resolve adb.exe from an explicit setting, PATH, or the app data tools dir.
pub fn find_adb(explicit: &str) -> Option<PathBuf> {
    let trimmed = explicit.trim();
    if !trimmed.is_empty() {
        let path = PathBuf::from(trimmed);
        if path.is_file() {
            return Some(path);
        }
    }

    let app_tools = crate::app_state::resolve_app_data_dir()
        .join("tools")
        .join("adb.exe");
    if app_tools.is_file() {
        return Some(app_tools);
    }

    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        for name in ["adb.exe", "adb"] {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Parse "adb devices -l" output.
pub fn parse_devices(output: &str) -> Vec<AdbDevice> {
    let mut out = Vec::new();
    for line in output.lines().skip(1) {
        let mut parts = line.split_whitespace();
        let Some(serial) = parts.next() else { continue };
        if serial.starts_with('*') {
            continue;
        }
        let Some(state) = parts.next() else { continue };
        if state != "device" {
            continue;
        }
        let model = parts
            .find_map(|part| part.strip_prefix("model:"))
            .unwrap_or(serial)
            .replace('_', " ");
        out.push(AdbDevice {
            serial: serial.to_string(),
            model,
        });
    }
    out
}

/// Build an adb command that never creates a visible console window.
///
/// adb.exe is a console program; without CREATE_NO_WINDOW every poll (every
/// few seconds) flashes a Windows Terminal / conhost window.
fn adb_command(adb: &Path) -> Command {
    let mut command = Command::new(adb);
    hide_console_window(&mut command);
    command
}

pub fn list_devices(adb: &Path) -> Result<Vec<AdbDevice>, String> {
    let output = adb_command(adb)
        .args(["devices", "-l"])
        .output()
        .map_err(|error| format!("adb devices failed: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(parse_devices(&String::from_utf8_lossy(&output.stdout)))
}

fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn shell(adb: &Path, serial: &str, command: &str) -> Result<String, String> {
    let output = adb_command(adb)
        .args(["-s", serial, "shell", command])
        .output()
        .map_err(|error| format!("adb shell failed: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn ensure_dir(adb: &Path, serial: &str, dir: &str) -> Result<(), String> {
    shell(adb, serial, &format!("mkdir -p {}", quote(dir))).map(|_| ())
}

pub fn remote_size(adb: &Path, serial: &str, path: &str) -> Option<u64> {
    shell(adb, serial, &format!("stat -c %s {}", quote(path)))
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
}

pub fn remove_remote(adb: &Path, serial: &str, path: &str) {
    let _ = shell(adb, serial, &format!("rm -f {}", quote(path)));
}

pub fn move_remote(adb: &Path, serial: &str, from: &str, to: &str) -> Result<(), String> {
    shell(adb, serial, &format!("mv -f {} {}", quote(from), quote(to))).map(|_| ())
}

/// Extract the integer before the first % in an adb progress line.
pub fn parse_percent(line: &str) -> Option<f64> {
    let percent_at = line.find('%')?;
    let prefix = &line[..percent_at];
    let digits: String = prefix
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    digits.parse::<f64>().ok()
}

fn read_progress<R: Read>(mut reader: R, progress: Arc<Mutex<f64>>) {
    // adb push -p writes progress records separated by \r, not only by
    // newlines. BufRead::lines() would miss them and leave the UI stuck at 0%.
    let mut buffer = [0u8; 4096];
    while let Ok(read) = reader.read(&mut buffer) {
        if read == 0 {
            break;
        }
        let chunk = String::from_utf8_lossy(&buffer[..read]);
        for part in chunk.split(['\r', '\n']) {
            if let Some(percent) = parse_percent(part) {
                if let Ok(mut current) = progress.lock() {
                    *current = percent;
                }
            }
        }
    }
}

/// Push one file, writing through a .part name and renaming on success.
pub fn push_file(
    adb: &Path,
    serial: &str,
    local: &Path,
    remote: &str,
    progress: Arc<Mutex<f64>>,
    cancel: Arc<AtomicBool>,
) -> Result<(), String> {
    let part = format!("{remote}.part");
    remove_remote(adb, serial, &part);
    let mut child = adb_command(adb)
        .args(["-s", serial, "push", "-p"])
        .arg(local)
        .arg(&part)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("adb push failed to start: {error}"))?;

    let stdout = child.stdout.take().map(|pipe| {
        let progress = progress.clone();
        std::thread::spawn(move || read_progress(pipe, progress))
    });
    let stderr = child.stderr.take().map(|pipe| {
        let progress = progress.clone();
        std::thread::spawn(move || read_progress(pipe, progress))
    });

    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            remove_remote(adb, serial, &part);
            return Err("CANCELLED".to_string());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if let Some(handle) = stdout {
                    let _ = handle.join();
                }
                if let Some(handle) = stderr {
                    let _ = handle.join();
                }
                if !status.success() {
                    remove_remote(adb, serial, &part);
                    return Err(format!("adb push exited with {status}"));
                }
                if let Ok(mut current) = progress.lock() {
                    *current = 100.0;
                }
                return move_remote(adb, serial, &part, remote);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(error) => {
                let _ = child.kill();
                remove_remote(adb, serial, &part);
                return Err(format!("adb push wait failed: {error}"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_connected_devices_and_skips_unauthorized() {
        let output = "List of devices attached\nR58M123 device product:p model:Pixel_7 device:foo transport_id:1\nABCDEF unauthorized usb:1-2\n";
        let devices = parse_devices(output);
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].serial, "R58M123");
        assert_eq!(devices[0].model, "Pixel 7");
    }

    #[test]
    fn parses_progress_percentages() {
        assert_eq!(parse_percent("[ 42%] /sdcard/a.mp4"), Some(42.0));
        assert_eq!(parse_percent("100% done"), Some(100.0));
        assert_eq!(parse_percent("no progress"), None);
    }

    #[test]
    fn reads_progress_delimited_by_carriage_returns() {
        let mut input = std::io::Cursor::new(b"[ 10%] /sdcard/a.mp4\r[ 42%] /sdcard/a.mp4\r");
        let progress = Arc::new(Mutex::new(0.0));
        read_progress(&mut input, progress.clone());
        assert_eq!(*progress.lock().unwrap(), 42.0);
    }

    #[test]
    fn shell_quoting_handles_single_quotes() {
        assert_eq!(quote("a b"), "'a b'");
        assert_eq!(quote("it's"), "'it'\\''s'");
    }
}
