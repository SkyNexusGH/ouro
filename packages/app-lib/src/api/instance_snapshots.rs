//! Ouro instance snapshots: save an instance's mods, configs, and packs, and
//! roll back to that state in one click. Worlds (saves), logs, screenshots, and
//! crash reports are not included.
//!
//! Snapshots live in `<app config dir>/ouro-snapshots/<instance id>/<snapshot id>/`.
//! Mod/pack archives are hard-linked when possible (they're replaced, never
//! edited in place), so snapshots of big modpacks take almost no extra space;
//! everything else is copied.

use crate::event::InstancePayloadType;
use crate::event::emit::emit_instance;
use crate::state::instances::adapters::sqlite;
use crate::{ErrorKind, State};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Folders inside an instance that a snapshot captures.
const SNAPSHOT_DIRS: &[&str] = &[
    "mods",
    "config",
    "resourcepacks",
    "shaderpacks",
    "datapacks",
    "defaultconfigs",
    "kubejs",
];
/// Single files inside an instance that a snapshot captures.
const SNAPSHOT_FILES: &[&str] =
    &["options.txt", "optionsof.txt", "optionsshaders.txt", "servers.dat"];
const META_FILE: &str = "ouro-snapshot.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub id: String,
    pub instance_id: String,
    pub label: String,
    /// RFC 3339 timestamp.
    pub created: String,
    /// True for snapshots Ouro took on its own (e.g. before a restore or update).
    pub automatic: bool,
    pub file_count: u64,
    pub size_bytes: u64,
}

fn snapshots_root(state: &State) -> PathBuf {
    state.directories.config_dir.join("ouro-snapshots")
}

fn instance_snapshots_dir(state: &State, instance_id: &str) -> crate::Result<PathBuf> {
    if instance_id.is_empty()
        || !instance_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(ErrorKind::InputError("Invalid instance ID".to_string()).into());
    }
    Ok(snapshots_root(state).join(instance_id))
}

async fn instance_dir(state: &State, instance_id: &str) -> crate::Result<PathBuf> {
    let instance = sqlite::instance_rows::get_instance_by_id(instance_id, &state.pool)
        .await?
        .ok_or_else(|| ErrorKind::InputError(format!("No instance with ID {instance_id}")))?;
    Ok(state.directories.instances_dir().join(&instance.path))
}

fn is_archive(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("jar") || e.eq_ignore_ascii_case("zip"))
}

/// Copies `src` into `dst` (a file or a whole folder). Archives are hard-linked
/// when possible. Returns (files, bytes). Symlinks are skipped.
fn copy_tree(src: &Path, dst: &Path, link_archives: bool) -> std::io::Result<(u64, u64)> {
    let meta = std::fs::symlink_metadata(src)?;
    if meta.file_type().is_symlink() {
        return Ok((0, 0));
    }
    if meta.is_file() {
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if !(link_archives && is_archive(src) && std::fs::hard_link(src, dst).is_ok()) {
            std::fs::copy(src, dst)?;
        }
        return Ok((1, meta.len()));
    }
    let mut files = 0;
    let mut bytes = 0;
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let (f, b) = copy_tree(&entry.path(), &dst.join(entry.file_name()), link_archives)?;
        files += f;
        bytes += b;
    }
    Ok((files, bytes))
}

fn remove_path(path: &Path) -> std::io::Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

async fn ensure_not_running(instance_id: &str) -> crate::Result<()> {
    if !crate::api::process::get_by_instance_id(instance_id).await?.is_empty() {
        return Err(ErrorKind::InputError(
            "Close Minecraft for this instance first.".to_string(),
        )
        .into());
    }
    Ok(())
}

async fn create_snapshot_inner(
    state: &State,
    instance_id: &str,
    label: String,
    automatic: bool,
) -> crate::Result<SnapshotInfo> {
    let source = instance_dir(state, instance_id).await?;
    let id = format!(
        "{}-{}",
        Utc::now().format("%Y%m%d-%H%M%S"),
        &uuid::Uuid::new_v4().simple().to_string()[..6]
    );
    let target = instance_snapshots_dir(state, instance_id)?.join(&id);
    let created = Utc::now().to_rfc3339();

    let (file_count, size_bytes) = {
        let source = source.clone();
        let target = target.clone();
        tokio::task::spawn_blocking(move || -> std::io::Result<(u64, u64)> {
            std::fs::create_dir_all(&target)?;
            let mut files = 0;
            let mut bytes = 0;
            for name in SNAPSHOT_DIRS.iter().chain(SNAPSHOT_FILES.iter()) {
                let from = source.join(name);
                if from.exists() {
                    let (f, b) = copy_tree(&from, &target.join(name), true)?;
                    files += f;
                    bytes += b;
                }
            }
            Ok((files, bytes))
        })
        .await
        .map_err(|e| ErrorKind::LauncherError(e.to_string()))??
    };

    let info = SnapshotInfo {
        id,
        instance_id: instance_id.to_string(),
        label,
        created,
        automatic,
        file_count,
        size_bytes,
    };
    tokio::fs::write(target.join(META_FILE), serde_json::to_vec_pretty(&info)?).await?;
    Ok(info)
}

/// Takes a snapshot of an instance's mods, configs, and packs.
#[tracing::instrument]
pub async fn create_snapshot(
    instance_id: &str,
    label: Option<String>,
) -> crate::Result<SnapshotInfo> {
    let state = State::get().await?;
    let label = label
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| "Snapshot".to_string());
    create_snapshot_inner(&state, instance_id, label, false).await
}

/// Takes an automatic snapshot (used before risky changes like updates).
pub async fn create_automatic_snapshot(
    instance_id: &str,
    label: &str,
) -> crate::Result<SnapshotInfo> {
    let state = State::get().await?;
    let info = create_snapshot_inner(&state, instance_id, label.to_string(), true).await?;
    prune_automatic(&state, instance_id, 5).await?;
    Ok(info)
}

/// Keeps only the newest `keep` automatic snapshots.
async fn prune_automatic(state: &State, instance_id: &str, keep: usize) -> crate::Result<()> {
    let automatic: Vec<SnapshotInfo> = list_snapshots_inner(state, instance_id)
        .await?
        .into_iter()
        .filter(|s| s.automatic)
        .collect();
    for old in automatic.into_iter().skip(keep) {
        let dir = instance_snapshots_dir(state, instance_id)?.join(&old.id);
        let _ = tokio::task::spawn_blocking(move || remove_path(&dir)).await;
    }
    Ok(())
}

async fn list_snapshots_inner(state: &State, instance_id: &str) -> crate::Result<Vec<SnapshotInfo>> {
    let dir = instance_snapshots_dir(state, instance_id)?;
    let mut out = Vec::new();
    let Ok(mut entries) = tokio::fs::read_dir(&dir).await else {
        return Ok(out);
    };
    while let Some(entry) = entries.next_entry().await? {
        let meta_path = entry.path().join(META_FILE);
        if let Ok(bytes) = tokio::fs::read(&meta_path).await
            && let Ok(info) = serde_json::from_slice::<SnapshotInfo>(&bytes)
        {
            out.push(info);
        }
    }
    out.sort_by(|a, b| b.created.cmp(&a.created));
    Ok(out)
}

/// Lists an instance's snapshots, newest first.
#[tracing::instrument]
pub async fn list_snapshots(instance_id: &str) -> crate::Result<Vec<SnapshotInfo>> {
    let state = State::get().await?;
    list_snapshots_inner(&state, instance_id).await
}

fn validate_snapshot_id(snapshot_id: &str) -> crate::Result<()> {
    if snapshot_id.is_empty()
        || !snapshot_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err(ErrorKind::InputError("Invalid snapshot ID".to_string()).into());
    }
    Ok(())
}

/// Rolls an instance back to a snapshot. An automatic "Before restore" snapshot
/// is taken first, so a restore can itself be undone.
#[tracing::instrument]
pub async fn restore_snapshot(instance_id: &str, snapshot_id: &str) -> crate::Result<()> {
    validate_snapshot_id(snapshot_id)?;
    let state = State::get().await?;
    ensure_not_running(instance_id).await?;
    let snapshot = instance_snapshots_dir(&state, instance_id)?.join(snapshot_id);
    if !snapshot.join(META_FILE).exists() {
        return Err(ErrorKind::InputError("That snapshot no longer exists.".to_string()).into());
    }

    create_snapshot_inner(&state, instance_id, "Before restore".to_string(), true).await?;

    let target = instance_dir(&state, instance_id).await?;
    tokio::task::spawn_blocking(move || -> std::io::Result<()> {
        for name in SNAPSHOT_DIRS.iter().chain(SNAPSHOT_FILES.iter()) {
            let current = target.join(name);
            let saved = snapshot.join(name);
            remove_path(&current)?;
            if saved.exists() {
                // Copy archives too (no hard link) so the snapshot stays independent.
                copy_tree(&saved, &current, false)?;
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| ErrorKind::LauncherError(e.to_string()))??;

    crate::state::instances::commands::sync_content_files(instance_id, &state).await?;
    prune_automatic(&state, instance_id, 5).await?;
    emit_instance(instance_id, InstancePayloadType::Edited).await?;
    Ok(())
}

/// Deletes a snapshot.
#[tracing::instrument]
pub async fn delete_snapshot(instance_id: &str, snapshot_id: &str) -> crate::Result<()> {
    validate_snapshot_id(snapshot_id)?;
    let state = State::get().await?;
    let dir = instance_snapshots_dir(&state, instance_id)?.join(snapshot_id);
    tokio::task::spawn_blocking(move || remove_path(&dir))
        .await
        .map_err(|e| ErrorKind::LauncherError(e.to_string()))??;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_tree_copies_and_links() {
        let tmp = std::env::temp_dir().join(format!("ouro-snap-test-{}", uuid::Uuid::new_v4()));
        let src = tmp.join("src");
        std::fs::create_dir_all(src.join("mods")).unwrap();
        std::fs::write(src.join("mods/a.jar"), b"jar").unwrap();
        std::fs::write(src.join("mods/b.txt"), b"cfg").unwrap();
        let (files, bytes) = copy_tree(&src.join("mods"), &tmp.join("dst/mods"), true).unwrap();
        assert_eq!((files, bytes), (2, 6));
        assert_eq!(std::fs::read(tmp.join("dst/mods/a.jar")).unwrap(), b"jar");
        remove_path(&tmp).unwrap();
        assert!(!tmp.exists());
    }

    #[test]
    fn rejects_path_tricks() {
        assert!(validate_snapshot_id("../x").is_err());
        assert!(validate_snapshot_id("20261203-101010-abc123").is_ok());
    }
}
