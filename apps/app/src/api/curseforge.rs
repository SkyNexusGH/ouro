//! Tauri commands for Ouro's CurseForge content source.
use crate::api::Result;
use std::path::PathBuf;
use theseus::curseforge_modpack::{self, CfConvertedModpack};
use theseus::curseforge::{
    self, CfClass, CfFile, CfInstallReport, CfProject, CfSearchResults, CfSort,
};

pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("curseforge")
        .invoke_handler(tauri::generate_handler![
            curseforge_available,
            curseforge_search,
            curseforge_get_project,
            curseforge_get_files,
            curseforge_install,
            curseforge_convert_modpack,
            curseforge_convert_modpack_file,
            curseforge_is_modpack_file,
        ])
        .build()
}

/// invoke('plugin:curseforge|curseforge_available')
#[tauri::command]
pub fn curseforge_available() -> bool {
    curseforge::is_available()
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn curseforge_search(
    query: Option<String>,
    class: CfClass,
    game_version: Option<String>,
    loader: Option<String>,
    sort: Option<CfSort>,
    index: Option<u32>,
    page_size: Option<u32>,
) -> Result<CfSearchResults> {
    Ok(curseforge::search(
        query,
        class,
        game_version,
        loader,
        sort,
        index.unwrap_or(0),
        page_size.unwrap_or(20),
    )
    .await?)
}

#[tauri::command]
pub async fn curseforge_get_project(project_id: u32) -> Result<CfProject> {
    Ok(curseforge::get_project(project_id).await?)
}

#[tauri::command]
pub async fn curseforge_get_files(
    project_id: u32,
    game_version: Option<String>,
    loader: Option<String>,
) -> Result<Vec<CfFile>> {
    Ok(curseforge::get_files(project_id, game_version, loader).await?)
}

#[tauri::command]
pub async fn curseforge_install(
    instance_id: String,
    project_id: u32,
    file_id: Option<u32>,
) -> Result<CfInstallReport> {
    Ok(curseforge::install_to_instance(&instance_id, project_id, file_id).await?)
}

/// Downloads a CurseForge modpack and converts it to an .mrpack file.
#[tauri::command]
pub async fn curseforge_convert_modpack(
    project_id: u32,
    file_id: Option<u32>,
) -> Result<CfConvertedModpack> {
    Ok(curseforge_modpack::convert_project(project_id, file_id).await?)
}

/// Converts a CurseForge modpack zip on disk to an .mrpack file.
#[tauri::command]
pub async fn curseforge_convert_modpack_file(
    path: PathBuf,
) -> Result<CfConvertedModpack> {
    Ok(curseforge_modpack::convert_file(path).await?)
}

/// Whether a file is a CurseForge modpack zip (has a minecraftModpack manifest).
#[tauri::command]
pub async fn curseforge_is_modpack_file(path: PathBuf) -> bool {
    curseforge_modpack::is_curseforge_modpack(path).await
}
