//! Converts CurseForge modpack zips into `.mrpack` files, so Ouro's existing
//! modpack installer can install them.
//!
//! `manifest.json` handling is adapted from Polyfrost OneClient
//! (GPL-3.0-only), `oneclient_content/src/modpacks/curseforge.rs`.
//! Copyright (C) 2023~CURRENT Polyfrost and Contributors.

use crate::api::curseforge::{
    self, CfBlockedFile, CfClass, CfProject, CfReleaseType,
};
use crate::util::fetch;
use crate::{ErrorKind, State};
use bytes::Bytes;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Cursor, Read, Write};
use std::path::PathBuf;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    minecraft: ManifestMinecraft,
    manifest_type: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    files: Vec<ManifestFile>,
    #[serde(default)]
    overrides: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ManifestMinecraft {
    version: String,
    #[serde(default)]
    mod_loaders: Vec<ManifestLoader>,
}

#[derive(Deserialize)]
struct ManifestLoader {
    id: String,
    #[serde(default)]
    primary: bool,
}

#[derive(Deserialize)]
struct ManifestFile {
    #[serde(rename = "projectID")]
    project_id: u32,
    #[serde(rename = "fileID")]
    file_id: u32,
}

/// The result of converting a CurseForge modpack.
#[derive(Clone, Debug, Serialize)]
pub struct CfConvertedModpack {
    /// Path of the generated `.mrpack`, ready for Ouro's modpack installer.
    pub mrpack_path: PathBuf,
    pub name: String,
    /// Files the authors don't allow Ouro to download; left out of the pack.
    pub blocked: Vec<CfBlockedFile>,
    /// Files CurseForge no longer has (deleted or unknown); left out.
    pub unresolved: u32,
}

fn read_manifest(bytes: &[u8]) -> crate::Result<Manifest> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|e| {
        ErrorKind::InputError(format!("Not a valid zip file: {e}"))
    })?;
    let mut entry = archive.by_name("manifest.json").map_err(|_| {
        ErrorKind::InputError(
            "This zip isn't a CurseForge modpack (no manifest.json).".to_string(),
        )
    })?;
    let mut text = String::new();
    entry.read_to_string(&mut text)?;
    let manifest: Manifest = serde_json::from_str(&text)?;
    if manifest.manifest_type != "minecraftModpack" {
        return Err(ErrorKind::InputError(
            "This zip isn't a Minecraft modpack.".to_string(),
        )
        .into());
    }
    Ok(manifest)
}

/// Whether a file on disk looks like a CurseForge modpack zip.
pub async fn is_curseforge_modpack(path: PathBuf) -> bool {
    match tokio::fs::read(&path).await {
        Ok(bytes) => read_manifest(&bytes).is_ok(),
        Err(_) => false,
    }
}

/// `forge-47.2.0` → (`forge`, `47.2.0`), mapped to `.mrpack` dependency keys.
fn loader_dependency(manifest: &Manifest) -> Option<(&'static str, String)> {
    let loader = manifest
        .minecraft
        .mod_loaders
        .iter()
        .find(|l| l.primary)
        .or_else(|| manifest.minecraft.mod_loaders.first())?;
    let (name, version) = loader.id.split_once('-')?;
    let key = match name.to_ascii_lowercase().as_str() {
        "forge" => "forge",
        "neoforge" => "neoforge",
        "fabric" => "fabric-loader",
        "quilt" => "quilt-loader",
        _ => return None,
    };
    Some((key, version.to_string()))
}

fn class_folder(class: Option<CfClass>) -> Option<&'static str> {
    match class.unwrap_or(CfClass::Mod) {
        CfClass::Mod => Some("mods"),
        CfClass::ResourcePack => Some("resourcepacks"),
        CfClass::ShaderPack => Some("shaderpacks"),
        CfClass::DataPack => Some("datapacks"),
        CfClass::Modpack => None,
    }
}

fn safe_file_stem(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "CurseForge modpack".to_string()
    } else {
        trimmed.chars().take(80).collect()
    }
}

async fn convert_bytes(
    bytes: Bytes,
    fallback_name: &str,
    state: &State,
) -> crate::Result<CfConvertedModpack> {
    let manifest = read_manifest(&bytes)?;
    let name = if manifest.name.trim().is_empty() {
        fallback_name.to_string()
    } else {
        manifest.name.trim().to_string()
    };

    let file_ids: Vec<u32> = manifest.files.iter().map(|f| f.file_id).collect();
    let files: HashMap<u32, curseforge::CfFile> =
        curseforge::get_files_by_id(&file_ids, state)
            .await?
            .into_iter()
            .map(|f| (f.id, f))
            .collect();
    let mut project_ids: Vec<u32> =
        manifest.files.iter().map(|f| f.project_id).collect();
    project_ids.sort_unstable();
    project_ids.dedup();
    let projects: HashMap<u32, CfProject> =
        curseforge::get_projects(project_ids)
            .await?
            .into_iter()
            .map(|p| (p.id, p))
            .collect();

    let mut index_files = Vec::new();
    let mut blocked = Vec::new();
    let mut unresolved = 0u32;
    for entry in &manifest.files {
        let (Some(file), Some(project)) =
            (files.get(&entry.file_id), projects.get(&entry.project_id))
        else {
            unresolved += 1;
            continue;
        };
        let Some(folder) = class_folder(project.class) else {
            continue;
        };
        let Some(download_url) = &file.download_url else {
            blocked.push(CfBlockedFile {
                project_id: project.id,
                project_name: project.name.clone(),
                file_name: file.file_name.clone(),
                page_url: curseforge::manual_download_url(project, file.id),
            });
            continue;
        };
        let Some(sha1) = &file.sha1 else {
            unresolved += 1;
            continue;
        };
        index_files.push(serde_json::json!({
            "path": format!("{folder}/{}", file.file_name),
            "hashes": { "sha1": sha1 },
            "downloads": [download_url],
            "fileSize": file.size,
        }));
    }

    let mut dependencies = serde_json::Map::new();
    dependencies.insert(
        "minecraft".to_string(),
        serde_json::Value::String(manifest.minecraft.version.clone()),
    );
    if let Some((key, version)) = loader_dependency(&manifest) {
        dependencies.insert(key.to_string(), serde_json::Value::String(version));
    }
    let index = serde_json::json!({
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": if manifest.version.is_empty() { "1.0.0".to_string() } else { manifest.version.clone() },
        "name": name,
        "summary": "Converted from a CurseForge modpack by Ouro",
        "files": index_files,
        "dependencies": dependencies,
    });

    let overrides_prefix = format!(
        "{}/",
        manifest
            .overrides
            .as_deref()
            .unwrap_or("overrides")
            .trim_matches('/')
    );

    let out_dir = std::env::temp_dir().join("ouro-curseforge");
    tokio::fs::create_dir_all(&out_dir).await?;
    let mrpack_path = out_dir.join(format!(
        "{} {}.mrpack",
        safe_file_stem(&name),
        &uuid::Uuid::new_v4().simple().to_string()[..8]
    ));

    let out_path = mrpack_path.clone();
    tokio::task::spawn_blocking(move || -> crate::Result<()> {
        let mut source = ZipArchive::new(Cursor::new(&bytes[..]))
            .map_err(|e| ErrorKind::InputError(e.to_string()))?;
        let out = std::fs::File::create(&out_path)?;
        let mut writer = ZipWriter::new(out);
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated);
        writer
            .start_file("modrinth.index.json", options)
            .map_err(|e| ErrorKind::InputError(e.to_string()))?;
        writer.write_all(serde_json::to_string_pretty(&index)?.as_bytes())?;

        for i in 0..source.len() {
            let entry = source
                .by_index_raw(i)
                .map_err(|e| ErrorKind::InputError(e.to_string()))?;
            let entry_name = entry
                .name()
                .map_err(|e| ErrorKind::InputError(e.to_string()))?
                .to_string();
            let Some(relative) = entry_name.strip_prefix(&overrides_prefix)
            else {
                continue;
            };
            // Skip empty names and anything that could escape the instance folder.
            if relative.is_empty()
                || relative.starts_with('/')
                || relative.contains('\\')
                || relative.split('/').any(|part| part == "..")
            {
                continue;
            }
            let new_name = format!("overrides/{relative}");
            writer
                .raw_copy_file_rename(entry, new_name)
                .map_err(|e| ErrorKind::InputError(e.to_string()))?;
        }
        writer
            .finish()
            .map_err(|e| ErrorKind::InputError(e.to_string()))?;
        Ok(())
    })
    .await
    .map_err(|e| ErrorKind::LauncherError(e.to_string()))??;

    Ok(CfConvertedModpack {
        mrpack_path,
        name,
        blocked,
        unresolved,
    })
}

/// Converts a CurseForge modpack zip on disk (e.g. dragged onto Ouro).
#[tracing::instrument]
pub async fn convert_file(path: PathBuf) -> crate::Result<CfConvertedModpack> {
    let state = State::get().await?;
    let bytes = Bytes::from(tokio::fs::read(&path).await?);
    let fallback = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "CurseForge modpack".to_string());
    convert_bytes(bytes, &fallback, &state).await
}

/// Downloads a CurseForge modpack (newest release when `file_id` is `None`)
/// and converts it.
#[tracing::instrument]
pub async fn convert_project(
    project_id: u32,
    file_id: Option<u32>,
) -> crate::Result<CfConvertedModpack> {
    let state = State::get().await?;
    let project = curseforge::get_project(project_id).await?;
    let file = match file_id {
        Some(id) => curseforge::get_files_by_id(&[id], &state)
            .await?
            .into_iter()
            .next(),
        None => {
            let files = curseforge::get_files(project_id, None, None).await?;
            files
                .iter()
                .find(|f| f.release_type == CfReleaseType::Release)
                .or_else(|| files.first())
                .cloned()
        }
    }
    .ok_or_else(|| {
        ErrorKind::InputError(format!("{} has no files to install.", project.name))
    })?;

    let Some(url) = &file.download_url else {
        return Err(ErrorKind::InputError(format!(
            "The author of {} doesn't allow downloads from other launchers. Download it from {} and drag the zip onto Ouro.",
            project.name,
            curseforge::manual_download_url(&project, file.id)
        ))
        .into());
    };
    let bytes = fetch::fetch(
        url,
        file.sha1.as_deref(),
        None,
        None,
        &state.fetch_semaphore,
        &state.pool,
    )
    .await?;
    convert_bytes(bytes, &project.name, &state).await
}
