//! CurseForge content source for Ouro.
//!
//! Endpoint usage, class IDs, loader IDs, and the file fingerprint algorithm
//! are adapted from Polyfrost OneClient (GPL-3.0-only),
//! `oneclient_content/src/packages/provider/curseforge.rs` and
//! `file_identity.rs`. Copyright (C) 2023~CURRENT Polyfrost and Contributors.
//!
//! The API key is read at build time from `CURSEFORGE_API_KEY` in
//! `packages/app-lib/.env` (git-ignored). Without it, every call fails with a
//! clear "not configured" error and [`is_available`] returns `false`.

use crate::state::{ModLoader, ProjectType};
use crate::util::fetch::{self, FetchSemaphore};
use crate::{ErrorKind, State};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const API_URL: &str = "https://api.curseforge.com/v1";
const MINECRAFT_GAME_ID: u32 = 432;
const WEBSITE_URL: &str = "https://www.curseforge.com/minecraft";

fn api_key() -> Option<&'static str> {
    option_env!("CURSEFORGE_API_KEY").filter(|key| !key.trim().is_empty())
}

/// Whether this build has a CurseForge API key.
#[must_use]
pub fn is_available() -> bool {
    api_key().is_some()
}

/// Content classes Ouro can browse on CurseForge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CfClass {
    Mod,
    Modpack,
    ResourcePack,
    ShaderPack,
    DataPack,
}

impl CfClass {
    fn id(self) -> u32 {
        match self {
            Self::Mod => 6,
            Self::Modpack => 4471,
            Self::ResourcePack => 12,
            Self::ShaderPack => 6552,
            Self::DataPack => 6945,
        }
    }

    fn from_id(id: u32) -> Option<Self> {
        Some(match id {
            6 => Self::Mod,
            4471 => Self::Modpack,
            12 => Self::ResourcePack,
            6552 => Self::ShaderPack,
            6945 => Self::DataPack,
            _ => return None,
        })
    }

    fn project_type(self) -> Option<ProjectType> {
        match self {
            Self::Mod => Some(ProjectType::Mod),
            Self::ResourcePack => Some(ProjectType::ResourcePack),
            Self::ShaderPack => Some(ProjectType::ShaderPack),
            Self::DataPack => Some(ProjectType::DataPack),
            Self::Modpack => None,
        }
    }
}

fn loader_type_id(loader: &str) -> Option<u32> {
    match loader.to_ascii_lowercase().as_str() {
        "forge" => Some(1),
        "fabric" => Some(4),
        "quilt" => Some(5),
        "neoforge" => Some(6),
        _ => None,
    }
}

#[cfg_attr(not(test), allow(dead_code))]
fn loader_name(id: u32) -> Option<&'static str> {
    match id {
        1 => Some("forge"),
        4 => Some("fabric"),
        5 => Some("quilt"),
        6 => Some("neoforge"),
        _ => None,
    }
}

/// Sort orders for CurseForge search.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CfSort {
    #[default]
    Relevance,
    Downloads,
    Updated,
    Newest,
}

impl CfSort {
    fn field(self) -> u32 {
        match self {
            Self::Relevance => 1,
            Self::Updated => 3,
            Self::Downloads => 6,
            Self::Newest => 11,
        }
    }
}

// ---------- wire types (CurseForge JSON) ----------

#[derive(Deserialize)]
struct Data<T> {
    data: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Paged<T> {
    data: T,
    pagination: Pagination,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pagination {
    index: u32,
    page_size: u32,
    total_count: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireMod {
    id: u32,
    name: String,
    slug: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    download_count: f64,
    #[serde(default)]
    date_modified: Option<String>,
    #[serde(default)]
    logo: Option<WireAsset>,
    #[serde(default)]
    authors: Vec<WireAuthor>,
    #[serde(default)]
    links: Option<WireLinks>,
    #[serde(default)]
    categories: Vec<WireCategory>,
    #[serde(default)]
    class_id: Option<u32>,
    #[serde(default)]
    allow_mod_distribution: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireAsset {
    #[serde(default)]
    thumbnail_url: Option<String>,
    #[serde(default)]
    url: Option<String>,
}

#[derive(Deserialize)]
struct WireAuthor {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireLinks {
    #[serde(default)]
    website_url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireCategory {
    name: String,
    #[serde(default)]
    icon_url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireFile {
    id: u32,
    mod_id: u32,
    display_name: String,
    file_name: String,
    release_type: u8,
    file_date: String,
    #[serde(default)]
    download_count: f64,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    hashes: Vec<WireHash>,
    #[serde(default)]
    download_url: Option<String>,
    #[serde(default)]
    file_length: u64,
    #[serde(default)]
    dependencies: Vec<WireDependency>,
}

#[derive(Deserialize)]
struct WireHash {
    value: String,
    algo: u8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireDependency {
    mod_id: u32,
    relation_type: u8,
}

// ---------- types returned to the frontend ----------

#[derive(Clone, Debug, Serialize)]
pub struct CfCategory {
    pub name: String,
    pub icon_url: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CfProject {
    pub id: u32,
    pub name: String,
    pub slug: String,
    pub summary: String,
    pub downloads: u64,
    pub icon_url: Option<String>,
    pub authors: Vec<String>,
    pub date_modified: Option<String>,
    pub website_url: String,
    pub class: Option<CfClass>,
    pub categories: Vec<CfCategory>,
    /// `false` when the author has blocked downloads from third-party apps.
    pub allows_third_party_downloads: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct CfSearchResults {
    pub hits: Vec<CfProject>,
    pub total: u32,
    pub index: u32,
    pub page_size: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CfReleaseType {
    Release,
    Beta,
    Alpha,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CfDependencyKind {
    Required,
    Optional,
    Embedded,
    Incompatible,
    Tool,
}

#[derive(Clone, Debug, Serialize)]
pub struct CfDependency {
    pub project_id: u32,
    pub kind: CfDependencyKind,
}

#[derive(Clone, Debug, Serialize)]
pub struct CfFile {
    pub id: u32,
    pub project_id: u32,
    pub display_name: String,
    pub file_name: String,
    pub release_type: CfReleaseType,
    pub date: String,
    pub downloads: u64,
    /// Minecraft versions only (loader names are split out into `loaders`).
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub sha1: Option<String>,
    pub size: u64,
    /// `None` when the author blocked third-party downloads of this file.
    pub download_url: Option<String>,
    pub dependencies: Vec<CfDependency>,
}

impl CfFile {
    #[must_use]
    pub fn is_blocked(&self) -> bool {
        self.download_url.is_none()
    }
}

/// A file Ouro wasn't allowed to download; the user must fetch it by hand.
#[derive(Clone, Debug, Serialize)]
pub struct CfBlockedFile {
    pub project_id: u32,
    pub project_name: String,
    pub file_name: String,
    pub page_url: String,
}

fn map_project(m: WireMod) -> CfProject {
    let website_url = m
        .links
        .and_then(|links| links.website_url)
        .unwrap_or_else(|| format!("{WEBSITE_URL}/mc-mods/{}", m.slug));
    CfProject {
        id: m.id,
        name: m.name,
        slug: m.slug,
        summary: m.summary,
        downloads: m.download_count.max(0.0) as u64,
        icon_url: m.logo.and_then(|logo| logo.thumbnail_url.or(logo.url)),
        authors: m.authors.into_iter().map(|author| author.name).collect(),
        date_modified: m.date_modified,
        website_url,
        class: m.class_id.and_then(CfClass::from_id),
        categories: m
            .categories
            .into_iter()
            .map(|c| CfCategory {
                name: c.name,
                icon_url: c.icon_url,
            })
            .collect(),
        allows_third_party_downloads: m.allow_mod_distribution != Some(false),
    }
}

fn map_file(f: WireFile) -> CfFile {
    let mut loaders = Vec::new();
    let mut game_versions = Vec::new();
    for version in f.game_versions {
        let lower = version.to_ascii_lowercase();
        if ["forge", "fabric", "quilt", "neoforge"].contains(&lower.as_str()) {
            loaders.push(lower);
        } else if version
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
        {
            game_versions.push(version);
        }
    }
    CfFile {
        id: f.id,
        project_id: f.mod_id,
        display_name: f.display_name,
        file_name: f.file_name,
        release_type: match f.release_type {
            2 => CfReleaseType::Beta,
            3 => CfReleaseType::Alpha,
            _ => CfReleaseType::Release,
        },
        date: f.file_date,
        downloads: f.download_count.max(0.0) as u64,
        game_versions,
        loaders,
        sha1: f
            .hashes
            .into_iter()
            .find(|hash| hash.algo == 1)
            .map(|hash| hash.value.to_ascii_lowercase()),
        size: f.file_length,
        download_url: f.download_url.filter(|url| !url.is_empty()),
        dependencies: f
            .dependencies
            .into_iter()
            .map(|d| CfDependency {
                project_id: d.mod_id,
                kind: match d.relation_type {
                    3 => CfDependencyKind::Required,
                    5 => CfDependencyKind::Incompatible,
                    1 | 6 => CfDependencyKind::Embedded,
                    4 => CfDependencyKind::Tool,
                    _ => CfDependencyKind::Optional,
                },
            })
            .collect(),
    }
}

// ---------- HTTP ----------

async fn request<T: serde::de::DeserializeOwned>(
    method: Method,
    path_and_query: &str,
    body: Option<serde_json::Value>,
    semaphore: &FetchSemaphore,
    state: &State,
) -> crate::Result<T> {
    let Some(key) = api_key() else {
        return Err(ErrorKind::InputError(
            "CurseForge isn't set up in this build of Ouro yet (no API key)."
                .to_string(),
        )
        .into());
    };
    let bytes = fetch::fetch_advanced(
        method,
        &format!("{API_URL}{path_and_query}"),
        None,
        body,
        Some(("x-api-key", key)),
        None,
        None,
        None,
        semaphore,
        &state.pool,
    )
    .await?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn encode(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

/// Searches CurseForge for Minecraft content.
#[tracing::instrument]
#[allow(clippy::too_many_arguments)]
pub async fn search(
    query: Option<String>,
    class: CfClass,
    game_version: Option<String>,
    loader: Option<String>,
    sort: Option<CfSort>,
    index: u32,
    page_size: u32,
) -> crate::Result<CfSearchResults> {
    let state = State::get().await?;
    let page_size = page_size.clamp(1, 50);
    let mut url = format!(
        "/mods/search?gameId={MINECRAFT_GAME_ID}&classId={}&pageSize={page_size}&index={index}&sortField={}&sortOrder=desc",
        class.id(),
        sort.unwrap_or_default().field(),
    );
    if let Some(query) = query.filter(|q| !q.trim().is_empty()) {
        url.push_str(&format!("&searchFilter={}", encode(query.trim())));
    }
    if let Some(version) = game_version.filter(|v| !v.is_empty()) {
        url.push_str(&format!("&gameVersion={}", encode(&version)));
    }
    if class == CfClass::Mod || class == CfClass::Modpack {
        if let Some(loader_id) = loader.as_deref().and_then(loader_type_id) {
            url.push_str(&format!("&modLoaderType={loader_id}"));
        }
    }
    let page: Paged<Vec<WireMod>> =
        request(Method::GET, &url, None, &state.api_semaphore, &state).await?;
    Ok(CfSearchResults {
        hits: page.data.into_iter().map(map_project).collect(),
        total: page.pagination.total_count.min(10_000),
        index: page.pagination.index,
        page_size: page.pagination.page_size,
    })
}

/// Gets one CurseForge project.
#[tracing::instrument]
pub async fn get_project(project_id: u32) -> crate::Result<CfProject> {
    let state = State::get().await?;
    let data: Data<WireMod> = request(
        Method::GET,
        &format!("/mods/{project_id}"),
        None,
        &state.api_semaphore,
        &state,
    )
    .await?;
    Ok(map_project(data.data))
}

/// Gets several CurseForge projects at once.
#[tracing::instrument]
pub async fn get_projects(project_ids: Vec<u32>) -> crate::Result<Vec<CfProject>> {
    if project_ids.is_empty() {
        return Ok(Vec::new());
    }
    let state = State::get().await?;
    let mut projects = Vec::new();
    for chunk in project_ids.chunks(500) {
        let data: Data<Vec<WireMod>> = request(
            Method::POST,
            "/mods",
            Some(serde_json::json!({ "modIds": chunk })),
            &state.api_semaphore,
            &state,
        )
        .await?;
        projects.extend(data.data.into_iter().map(map_project));
    }
    Ok(projects)
}

/// Lists a project's files, newest first, optionally filtered.
#[tracing::instrument]
pub async fn get_files(
    project_id: u32,
    game_version: Option<String>,
    loader: Option<String>,
) -> crate::Result<Vec<CfFile>> {
    let state = State::get().await?;
    let mut url = format!("/mods/{project_id}/files?pageSize=50&index=0");
    if let Some(version) = game_version.filter(|v| !v.is_empty()) {
        url.push_str(&format!("&gameVersion={}", encode(&version)));
    }
    if let Some(loader_id) = loader.as_deref().and_then(loader_type_id) {
        url.push_str(&format!("&modLoaderType={loader_id}"));
    }
    let page: Paged<Vec<WireFile>> =
        request(Method::GET, &url, None, &state.api_semaphore, &state).await?;
    let mut files: Vec<CfFile> = page.data.into_iter().map(map_file).collect();
    files.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(files)
}

/// Gets several CurseForge files by file ID.
pub(crate) async fn get_files_by_id(
    file_ids: &[u32],
    state: &State,
) -> crate::Result<Vec<CfFile>> {
    let mut files = Vec::new();
    for chunk in file_ids.chunks(500) {
        let data: Data<Vec<WireFile>> = request(
            Method::POST,
            "/mods/files",
            Some(serde_json::json!({ "fileIds": chunk })),
            &state.api_semaphore,
            state,
        )
        .await?;
        files.extend(data.data.into_iter().map(map_file));
    }
    Ok(files)
}

/// The CurseForge page where a user can download a blocked file by hand.
#[must_use]
pub fn manual_download_url(project: &CfProject, file_id: u32) -> String {
    format!("{}/download/{file_id}", project.website_url.trim_end_matches('/'))
}

/// Picks the best file for a game version + loader: newest release, then
/// newest beta, then newest alpha.
fn pick_file<'a>(
    files: &'a [CfFile],
    game_version: &str,
    loader: Option<&str>,
    needs_loader: bool,
) -> Option<&'a CfFile> {
    let compatible = |file: &&CfFile| {
        file.game_versions.iter().any(|v| v == game_version)
            && (!needs_loader
                || file.loaders.is_empty()
                || loader.is_some_and(|l| file.loaders.iter().any(|fl| fl == l)))
    };
    [
        CfReleaseType::Release,
        CfReleaseType::Beta,
        CfReleaseType::Alpha,
    ]
    .into_iter()
    .find_map(|release| {
        files
            .iter()
            .filter(compatible)
            .find(|file| file.release_type == release)
    })
}

/// What happened when installing CurseForge content into an instance.
#[derive(Clone, Debug, Default, Serialize)]
pub struct CfInstallReport {
    /// Instance-relative paths of files that were installed.
    pub installed: Vec<String>,
    /// Files the author doesn't allow Ouro to download.
    pub blocked: Vec<CfBlockedFile>,
    /// Required dependencies with no file for this game version/loader.
    pub missing_dependencies: Vec<String>,
}

/// Installs a CurseForge file (or the best file for the instance when
/// `file_id` is `None`) into an instance, along with its required
/// dependencies.
#[tracing::instrument]
pub async fn install_to_instance(
    instance_id: &str,
    project_id: u32,
    file_id: Option<u32>,
) -> crate::Result<CfInstallReport> {
    let state = State::get().await?;
    let metadata = crate::api::instance::get(instance_id)
        .await?
        .ok_or_else(|| {
            ErrorKind::InputError(format!("No instance with ID {instance_id}"))
        })?;
    let game_version = metadata.applied_content_set.game_version.clone();
    let loader = match metadata.applied_content_set.loader {
        ModLoader::Vanilla => None,
        other => Some(other.as_str().to_string()),
    };

    let mut report = CfInstallReport::default();
    let mut seen = HashSet::new();
    let mut queue = vec![(project_id, file_id)];

    while let Some((pid, fid)) = queue.pop() {
        if !seen.insert(pid) {
            continue;
        }
        let project = get_project(pid).await?;
        let class = project.class.unwrap_or(CfClass::Mod);
        let Some(project_type) = class.project_type() else {
            return Err(ErrorKind::InputError(
                "Modpacks can't be added to an existing instance.".to_string(),
            )
            .into());
        };

        let file = match fid {
            Some(fid) => get_files_by_id(&[fid], &state)
                .await?
                .into_iter()
                .next()
                .ok_or_else(|| {
                    ErrorKind::InputError(format!(
                        "CurseForge file {fid} not found"
                    ))
                })?,
            None => {
                let files = get_files(
                    pid,
                    Some(game_version.clone()),
                    if class == CfClass::Mod { loader.clone() } else { None },
                )
                .await?;
                match pick_file(
                    &files,
                    &game_version,
                    loader.as_deref(),
                    class == CfClass::Mod,
                ) {
                    Some(file) => file.clone(),
                    None if pid == project_id => {
                        return Err(ErrorKind::InputError(format!(
                            "{} has no file for Minecraft {game_version}{}.",
                            project.name,
                            loader
                                .as_deref()
                                .map(|l| format!(" ({l})"))
                                .unwrap_or_default()
                        ))
                        .into());
                    }
                    None => {
                        report.missing_dependencies.push(project.name.clone());
                        continue;
                    }
                }
            }
        };

        for dependency in &file.dependencies {
            if dependency.kind == CfDependencyKind::Required {
                queue.push((dependency.project_id, None));
            }
        }

        let Some(download_url) = file.download_url.clone() else {
            report.blocked.push(CfBlockedFile {
                project_id: pid,
                project_name: project.name.clone(),
                file_name: file.file_name.clone(),
                page_url: manual_download_url(&project, file.id),
            });
            continue;
        };

        let bytes = fetch::fetch(
            &download_url,
            file.sha1.as_deref(),
            None,
            None,
            &state.fetch_semaphore,
            &state.pool,
        )
        .await?;
        let path = crate::api::instance::add_project_bytes_public(
            instance_id,
            &file.file_name,
            bytes,
            file.sha1.as_deref(),
            Some(project_type),
        )
        .await?;
        report.installed.push(path);
    }

    Ok(report)
}

/// CurseForge's file fingerprint: MurmurHash2 (seed 1) over the file bytes
/// with whitespace (0x09, 0x0A, 0x0D, 0x20) removed.
#[must_use]
pub fn fingerprint(bytes: &[u8]) -> u32 {
    const M: u32 = 0x5bd1_e995;
    let is_ws = |b: u8| matches!(b, 0x09 | 0x0a | 0x0d | 0x20);
    let len = bytes.iter().filter(|b| !is_ws(**b)).count();
    let mut hash = 1u32 ^ (len as u32);
    let mut chunk: u32 = 0;
    let mut chunk_bits = 0u32;
    for &byte in bytes.iter().filter(|b| !is_ws(**b)) {
        chunk |= u32::from(byte) << chunk_bits;
        chunk_bits += 8;
        if chunk_bits == 32 {
            let mixed = chunk.wrapping_mul(M);
            let folded = (mixed ^ (mixed >> 24)).wrapping_mul(M);
            hash = hash.wrapping_mul(M) ^ folded;
            chunk = 0;
            chunk_bits = 0;
        }
    }
    if chunk_bits > 0 {
        hash = (hash ^ chunk).wrapping_mul(M);
    }
    let mixed = (hash ^ (hash >> 13)).wrapping_mul(M);
    mixed ^ (mixed >> 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_ignores_whitespace() {
        assert_eq!(fingerprint(b"a b\tc\r\nd"), fingerprint(b"abcd"));
    }

    #[test]
    fn fingerprint_matches_reference_murmur2() {
        // Values from an independent MurmurHash2 (seed 1) implementation.
        assert_eq!(fingerprint(b"hello"), 2_788_266_382);
        assert_eq!(fingerprint(b"Minecraft mod jar contents!"), 4_069_550_421);
        assert_eq!(fingerprint(b""), 1_540_447_798);
    }

    #[test]
    fn loader_ids_round_trip() {
        for loader in ["forge", "fabric", "quilt", "neoforge"] {
            assert_eq!(loader_name(loader_type_id(loader).unwrap()), Some(loader));
        }
    }
}
