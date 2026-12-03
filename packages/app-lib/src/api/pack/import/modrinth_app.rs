//! Ouro: import instances from the Modrinth App.
//!
//! Ouro is a fork of the Modrinth App, so the Modrinth App's `app.db` uses the
//! same schema as Ouro's. It is opened read-only; nothing in the Modrinth App's
//! data is changed. Instance files are copied, never moved.

use std::path::{Path, PathBuf};

use sqlx::Row;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};

use crate::{
    ErrorKind, State,
    install::{InstallPhaseDetails, InstallProgressReporter},
    prelude::ModLoader,
    state::{AppliedContentSetPatch, EditInstance, InstanceInstallStage},
};

use super::{finish_import, recache_icon};

/// The Modrinth App's default data folder (contains `app.db`).
pub fn default_path() -> Option<PathBuf> {
    let dir = dirs::data_dir()?.join("ModrinthApp");
    dir.join("app.db").exists().then_some(dir)
}

async fn open_db(base_path: &Path) -> crate::Result<SqlitePool> {
    let db = base_path.join("app.db");
    if !db.exists() {
        return Err(ErrorKind::InputError(
            "No Modrinth App data found in that folder.".to_string(),
        )
        .into());
    }
    let options = SqliteConnectOptions::new().filename(db).read_only(true);
    Ok(SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await?)
}

/// Where the Modrinth App keeps instance folders (honours its custom folder setting).
async fn instances_dir(pool: &SqlitePool, base_path: &Path) -> PathBuf {
    let custom: Option<String> = sqlx::query("SELECT custom_dir FROM settings LIMIT 1")
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .and_then(|row| row.try_get::<Option<String>, _>("custom_dir").ok().flatten())
        .filter(|dir| !dir.trim().is_empty());
    custom
        .map(PathBuf::from)
        .unwrap_or_else(|| base_path.to_path_buf())
        .join("profiles")
}

/// Folder names of Modrinth App instances that exist on disk.
pub async fn list_instances(base_path: &Path) -> crate::Result<Vec<String>> {
    let pool = open_db(base_path).await?;
    let dir = instances_dir(&pool, base_path).await;
    let rows = sqlx::query("SELECT path FROM instances ORDER BY name")
        .fetch_all(&pool)
        .await?;
    pool.close().await;
    Ok(rows
        .into_iter()
        .filter_map(|row| row.try_get::<String, _>("path").ok())
        .filter(|path| dir.join(path).is_dir())
        .collect())
}

pub async fn is_valid_modrinth_app(base_path: &Path, instance_folder: &str) -> bool {
    list_instances(base_path)
        .await
        .is_ok_and(|instances| instances.iter().any(|i| i == instance_folder))
}

pub async fn import_modrinth_app(
    base_path: PathBuf,
    instance_folder: String,
    instance_id: &str,
    reporter: InstallProgressReporter,
    details: InstallPhaseDetails,
) -> crate::Result<()> {
    let state = State::get().await?;
    let pool = open_db(&base_path).await?;
    let folder = instances_dir(&pool, &base_path).await.join(&instance_folder);
    let row = sqlx::query(
        "SELECT i.name, i.icon_path, cs.game_version, cs.loader, cs.loader_version
         FROM instances i
         LEFT JOIN instance_content_sets cs ON cs.id = i.applied_content_set_id
         WHERE i.path = ?",
    )
    .bind(&instance_folder)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| {
        ErrorKind::InputError(format!(
            "Couldn't find “{instance_folder}” in the Modrinth App."
        ))
    })?;
    pool.close().await;

    let name: String = row.try_get("name").unwrap_or_else(|_| instance_folder.clone());
    let icon_path: Option<String> = row.try_get("icon_path").ok().flatten();
    let game_version: Option<String> = row.try_get("game_version").ok().flatten();
    let loader: Option<String> = row.try_get("loader").ok().flatten();
    let loader_version: Option<String> = row.try_get("loader_version").ok().flatten();

    let Some(game_version) = game_version else {
        return Err(ErrorKind::InputError(format!(
            "“{name}” in the Modrinth App has no Minecraft version set."
        ))
        .into());
    };

    let icon = match icon_path {
        Some(path) if Path::new(&path).exists() => {
            recache_icon(PathBuf::from(path)).await.ok().flatten()
        }
        _ => None,
    };

    let mod_loader = loader
        .as_deref()
        .map(ModLoader::from_string)
        .unwrap_or(ModLoader::Vanilla);
    let loader_version = crate::launcher::get_loader_version_from_profile(
        &game_version,
        mod_loader,
        loader_version.as_deref(),
        &state.directories,
    )
    .await?;

    crate::api::instance::edit(
        instance_id,
        EditInstance {
            install_stage: Some(InstanceInstallStage::PackInstalling),
            name: Some(name),
            icon_path: Some(icon.map(|x| x.to_string_lossy().to_string())),
            content_set_patch: Some(AppliedContentSetPatch {
                source_kind: None,
                game_version: Some(game_version),
                protocol_version: Some(None),
                loader: Some(mod_loader),
                loader_version: Some(loader_version.map(|x| x.id)),
            }),
            ..EditInstance::default()
        },
    )
    .await?;

    finish_import(instance_id, folder, &state, reporter, details).await?;
    Ok(())
}
