//! Workshop video discovery for the built-in sync engine.
//!
//! Only mp4 video wallpapers can be played on a phone, so scene/web projects
//! are ignored even though WEFT can display them on the desktop.

use std::path::{Path, PathBuf};

use crate::we_client::workshop_content_dirs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoWallpaper {
    pub id: String,
    pub title: String,
    pub path: PathBuf,
    pub size: u64,
}

/// Walk every Steam workshop content directory for 431960 and collect mp4s.
pub fn scan() -> Vec<VideoWallpaper> {
    scan_from(workshop_content_dirs())
}

fn scan_from(dirs: Vec<PathBuf>) -> Vec<VideoWallpaper> {
    let mut out = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let folder = entry.path();
            if !folder.is_dir() {
                continue;
            }
            let Some(id) = folder.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let Some(wallpaper) = project_video(&folder, id) else {
                continue;
            };
            out.push(wallpaper);
        }
    }
    out
}

fn project_video(folder: &Path, id: &str) -> Option<VideoWallpaper> {
    let raw = std::fs::read_to_string(folder.join("project.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let file = value.get("file")?.as_str()?.trim();
    if file.is_empty() {
        return None;
    }
    let path = folder.join(file);
    if !path.is_file() {
        return None;
    }
    if !path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("mp4"))
        .unwrap_or(false)
    {
        return None;
    }
    let size = std::fs::metadata(&path).ok()?.len();
    let title = value
        .get("title")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or(id)
        .to_string();
    Some(VideoWallpaper {
        id: id.to_string(),
        title,
        path,
        size,
    })
}

pub fn passes_size_filter(size: u64, min: u64, max: u64) -> bool {
    size >= min && size <= max
}

/// Build a safe phone-side file name: title [id].mp4.
pub fn remote_name(title: &str, id: &str) -> String {
    let mut safe = String::with_capacity(title.len());
    for ch in title.chars() {
        let bad = matches!(
            ch,
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\r' | '\n' | '\t'
        ) || (ch as u32) < 0x20;
        safe.push(if bad { '_' } else { ch });
    }
    let trimmed = safe.trim().trim_end_matches('.');
    let mut name: String = trimmed.chars().take(120).collect();
    if name.is_empty() {
        name = "video".to_string();
    }
    format!("{name} [{id}].mp4")
}

/// Join an Android directory and a file name with exactly one slash.
pub fn remote_path(remote_dir: &str, name: &str) -> String {
    let dir = remote_dir.trim().trim_end_matches('/');
    if dir.is_empty() {
        format!("/{name}")
    } else {
        format!("{dir}/{name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(root: &Path, id: &str, file: &str) -> PathBuf {
        let folder = root.join(id);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("project.json"),
            format!(r#"{{"title":"Test {id}","file":"{file}"}}"#),
        )
        .unwrap();
        std::fs::write(folder.join(file), vec![0u8; 16]).unwrap();
        folder
    }

    #[test]
    fn finds_only_existing_mp4_projects() {
        let dir = tempfile::tempdir().unwrap();
        project(dir.path(), "100", "video.mp4");
        project(dir.path(), "200", "scene.json");
        let found = scan_from(vec![dir.path().to_path_buf()]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "100");
        assert_eq!(found[0].size, 16);
    }

    #[test]
    fn size_filter_is_inclusive() {
        assert!(passes_size_filter(10, 5, 100));
        assert!(!passes_size_filter(4, 5, 100));
        assert!(!passes_size_filter(101, 5, 100));
        assert!(passes_size_filter(999, 0, u64::MAX));
    }

    #[test]
    fn remote_names_are_safe() {
        assert_eq!(remote_name("a/b:c*?", "42"), "a_b_c__ [42].mp4");
        assert_eq!(remote_name("", "42"), "video [42].mp4");
        assert_eq!(
            remote_path("/sdcard/.WEFT/", "x.mp4"),
            "/sdcard/.WEFT/x.mp4"
        );
    }
}
