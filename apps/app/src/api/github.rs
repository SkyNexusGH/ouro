//! Tauri commands for installing mods from GitHub releases.
use crate::api::Result;
use theseus::github_releases::{self, GhRepoReleases};
use theseus::crash_helper::{self, CrashAnalysis};
use theseus::instance_snapshots::{self, SnapshotInfo};
use theseus::mod_checker::{self, ModIssue};
use theseus::skin_finder::{self, FoundSkinFile};

pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("github")
        .invoke_handler(tauri::generate_handler![
            github_get_releases,
            github_install_asset,
            ouro_find_recent_skin_downloads,
            ouro_snapshot_create,
            ouro_snapshot_list,
            ouro_snapshot_restore,
            ouro_snapshot_delete,
            ouro_analyze_crash,
            ouro_check_mods,
        ])
        .build()
}

/// invoke('plugin:github|github_get_releases', { repo })
#[tauri::command]
pub async fn github_get_releases(repo: String) -> Result<GhRepoReleases> {
    Ok(github_releases::get_releases(&repo).await?)
}

/// invoke('plugin:github|github_install_asset', { instanceId, repo, downloadUrl })
#[tauri::command]
pub async fn github_install_asset(
    instance_id: String,
    repo: String,
    download_url: String,
) -> Result<String> {
    Ok(github_releases::install_asset(&instance_id, &repo, &download_url).await?)
}

/// Ouro "Find skins": skin-shaped PNGs downloaded since `since_ms`.
/// invoke('plugin:github|ouro_find_recent_skin_downloads', { sinceMs })
#[tauri::command]
pub async fn ouro_find_recent_skin_downloads(since_ms: u64) -> Result<Vec<FoundSkinFile>> {
    Ok(skin_finder::find_recent_skin_downloads(since_ms).await?)
}


/// Ouro snapshots: invoke('plugin:github|ouro_snapshot_create', { instanceId, label })
#[tauri::command]
pub async fn ouro_snapshot_create(
    instance_id: String,
    label: Option<String>,
) -> Result<SnapshotInfo> {
    Ok(instance_snapshots::create_snapshot(&instance_id, label).await?)
}

#[tauri::command]
pub async fn ouro_snapshot_list(instance_id: String) -> Result<Vec<SnapshotInfo>> {
    Ok(instance_snapshots::list_snapshots(&instance_id).await?)
}

#[tauri::command]
pub async fn ouro_snapshot_restore(instance_id: String, snapshot_id: String) -> Result<()> {
    Ok(instance_snapshots::restore_snapshot(&instance_id, &snapshot_id).await?)
}

#[tauri::command]
pub async fn ouro_snapshot_delete(instance_id: String, snapshot_id: String) -> Result<()> {
    Ok(instance_snapshots::delete_snapshot(&instance_id, &snapshot_id).await?)
}

/// Ouro crash helper: explains a crash from the last `within_minutes` minutes.
#[tauri::command]
pub async fn ouro_analyze_crash(
    instance_id: String,
    within_minutes: Option<u64>,
) -> Result<Option<CrashAnalysis>> {
    Ok(crash_helper::analyze_recent_crash(&instance_id, within_minutes.unwrap_or(5)).await?)
}

/// Ouro mod checker: duplicates and wrong-loader mods.
#[tauri::command]
pub async fn ouro_check_mods(instance_id: String) -> Result<Vec<ModIssue>> {
    Ok(mod_checker::check_mods(&instance_id).await?)
}
