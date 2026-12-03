//! "Find skins" helper: after the user opens a skin website in their own
//! browser and downloads a skin, Ouro spots the new skin file in their
//! Downloads folder and offers to add it. Ouro never fetches anything from the
//! skin sites itself (their terms forbid automated access).

use serde::Serialize;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

#[derive(Clone, Debug, Serialize)]
pub struct FoundSkinFile {
    pub path: PathBuf,
    pub file_name: String,
    /// Last-modified time, in milliseconds since the Unix epoch.
    pub modified_ms: u64,
}

/// Whether the first bytes are a PNG header for a 64x64 or 64x32 image.
fn is_skin_png(header: &[u8]) -> bool {
    if header.len() < 24 || header[..8] != [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a] {
        return false;
    }
    let width = u32::from_be_bytes([header[16], header[17], header[18], header[19]]);
    let height = u32::from_be_bytes([header[20], header[21], header[22], header[23]]);
    width == 64 && (height == 64 || height == 32)
}

/// Lists skin-shaped PNGs in the user's Downloads folder modified at or after
/// `since_ms`, newest first. Only the top level of Downloads is checked.
pub async fn find_recent_skin_downloads(since_ms: u64) -> crate::Result<Vec<FoundSkinFile>> {
    let Some(downloads) = dirs::download_dir() else {
        return Ok(Vec::new());
    };
    let mut found = Vec::new();
    let mut entries = match tokio::fs::read_dir(&downloads).await {
        Ok(entries) => entries,
        Err(_) => return Ok(Vec::new()),
    };
    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        let is_png = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("png"));
        if !is_png {
            continue;
        }
        let Ok(metadata) = entry.metadata().await else { continue };
        if !metadata.is_file() || metadata.len() > 512 * 1024 {
            continue;
        }
        let modified_ms = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        if modified_ms < since_ms {
            continue;
        }
        let mut header = [0u8; 24];
        let read_ok = async {
            use tokio::io::AsyncReadExt;
            let mut file = tokio::fs::File::open(&path).await?;
            file.read_exact(&mut header).await
        }
        .await
        .is_ok();
        if !read_ok || !is_skin_png(&header) {
            continue;
        }
        found.push(FoundSkinFile {
            file_name: path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            path,
            modified_ms,
        });
    }
    found.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::is_skin_png;

    fn header(w: u32, h: u32) -> Vec<u8> {
        let mut v = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
        v.extend_from_slice(b"IHDR");
        v.extend_from_slice(&w.to_be_bytes());
        v.extend_from_slice(&h.to_be_bytes());
        v
    }

    #[test]
    fn accepts_only_skin_sizes() {
        assert!(is_skin_png(&header(64, 64)));
        assert!(is_skin_png(&header(64, 32)));
        assert!(!is_skin_png(&header(128, 128)));
        assert!(!is_skin_png(b"not a png at all, nope"));
    }
}
