//! Ouro mod checker: looks inside each mod file in an instance to find the same
//! mod installed twice and mods built for a different mod loader.

use crate::state::instances::adapters::sqlite;
use crate::state::ModLoader;
use crate::{ErrorKind, State};
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModIssueKind {
    Duplicate,
    WrongLoader,
}

#[derive(Clone, Debug, Serialize)]
pub struct ModIssue {
    pub kind: ModIssueKind,
    pub title: String,
    pub detail: String,
    /// File names (inside the mods folder) involved.
    pub files: Vec<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ModFileInfo {
    ids: Vec<String>,
    fabric: bool,
    quilt: bool,
    forge: bool,
    neoforge: bool,
}

fn read_entry(archive: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Option<String> {
    let mut entry = archive.by_name(name).ok()?;
    if entry.size() > 1024 * 1024 {
        return None;
    }
    let mut text = String::new();
    entry.read_to_string(&mut text).ok()?;
    Some(text)
}

/// Pulls `modId="x"` values out of a mods.toml without a full TOML parse.
fn toml_mod_ids(text: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("modId") {
            let value = rest.trim_start().trim_start_matches('=').trim();
            let value = value.trim_matches(|c| c == '"' || c == '\'');
            let value = value.split(['"', '\'', '#']).next().unwrap_or(value).trim();
            if !value.is_empty() && !value.starts_with('$') {
                ids.push(value.to_string());
            }
        }
    }
    ids
}

fn inspect_jar(path: &Path) -> Option<ModFileInfo> {
    let file = std::fs::File::open(path).ok()?;
    let mut archive = zip::ZipArchive::new(file).ok()?;
    let mut info = ModFileInfo::default();

    if let Some(text) = read_entry(&mut archive, "fabric.mod.json")
        && let Ok(json) = serde_json::from_str::<serde_json::Value>(&text)
    {
        info.fabric = true;
        if let Some(id) = json.get("id").and_then(|v| v.as_str()) {
            info.ids.push(id.to_string());
        }
    }
    if let Some(text) = read_entry(&mut archive, "quilt.mod.json")
        && let Ok(json) = serde_json::from_str::<serde_json::Value>(&text)
    {
        info.quilt = true;
        if let Some(id) = json.pointer("/quilt_loader/id").and_then(|v| v.as_str())
            && !info.ids.iter().any(|i| i == id)
        {
            info.ids.push(id.to_string());
        }
    }
    if let Some(text) = read_entry(&mut archive, "META-INF/neoforge.mods.toml") {
        info.neoforge = true;
        for id in toml_mod_ids(&text) {
            if !info.ids.contains(&id) {
                info.ids.push(id);
            }
        }
    }
    if let Some(text) = read_entry(&mut archive, "META-INF/mods.toml") {
        info.forge = true;
        for id in toml_mod_ids(&text) {
            if !info.ids.contains(&id) {
                info.ids.push(id);
            }
        }
    }
    (info.fabric || info.quilt || info.forge || info.neoforge).then_some(info)
}

/// Whether a mod file can load on the instance's loader.
fn works_on(info: &ModFileInfo, loader: ModLoader) -> bool {
    match loader {
        ModLoader::Fabric => info.fabric,
        ModLoader::Quilt => info.fabric || info.quilt,
        ModLoader::Forge => info.forge,
        ModLoader::NeoForge => info.neoforge || info.forge,
        ModLoader::Vanilla => false,
    }
}

fn built_for(info: &ModFileInfo) -> String {
    let mut loaders = Vec::new();
    if info.fabric {
        loaders.push("Fabric");
    }
    if info.quilt {
        loaders.push("Quilt");
    }
    if info.forge {
        loaders.push("Forge");
    }
    if info.neoforge {
        loaders.push("NeoForge");
    }
    loaders.join(" / ")
}

/// Ids every loader ships or that are commonly bundled; not real duplicates.
fn ignored_id(id: &str) -> bool {
    matches!(id, "minecraft" | "java" | "forge" | "neoforge" | "fabricloader")
}

/// Checks an instance's enabled mods for duplicates and wrong-loader files.
#[tracing::instrument]
pub async fn check_mods(instance_id: &str) -> crate::Result<Vec<ModIssue>> {
    let state = State::get().await?;
    let instance = sqlite::instance_rows::get_instance_by_id(instance_id, &state.pool)
        .await?
        .ok_or_else(|| ErrorKind::InputError(format!("No instance with ID {instance_id}")))?;
    let metadata = crate::api::instance::get(instance_id)
        .await?
        .ok_or_else(|| ErrorKind::InputError(format!("No instance with ID {instance_id}")))?;
    let loader = metadata.applied_content_set.loader;
    let mods_dir = state.directories.instances_dir().join(&instance.path).join("mods");

    tokio::task::spawn_blocking(move || -> Vec<ModIssue> {
        let mut issues = Vec::new();
        let mut by_id: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let Ok(entries) = std::fs::read_dir(&mods_dir) else {
            return issues;
        };
        let mut files: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        files.sort();
        for path in files {
            let is_jar = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("jar"));
            if !is_jar {
                continue; // .disabled files and others are skipped
            }
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let Some(info) = inspect_jar(&path) else { continue };
            if loader != ModLoader::Vanilla && !works_on(&info, loader) {
                issues.push(ModIssue {
                    kind: ModIssueKind::WrongLoader,
                    title: format!("{name} is made for {}", built_for(&info)),
                    detail: format!(
                        "This instance uses {}. This mod won't load and may stop the game from starting.",
                        loader.as_str()
                    ),
                    files: vec![name.clone()],
                });
            }
            for id in info.ids {
                if !ignored_id(&id) {
                    by_id.entry(id).or_default().push(name.clone());
                }
            }
        }
        for (id, names) in by_id {
            if names.len() > 1 {
                issues.push(ModIssue {
                    kind: ModIssueKind::Duplicate,
                    title: format!("“{id}” is installed {} times", names.len()),
                    detail: "Keep the newest file and remove the others, or the game may crash.".to_string(),
                    files: names,
                });
            }
        }
        issues
    })
    .await
    .map_err(|e| ErrorKind::LauncherError(e.to_string()).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_toml_mod_ids() {
        let text = "[[mods]]\nmodId=\"create\" # main\n[[mods]]\n  modId = 'flywheel'\nmodId=\"${file.jarVersion}\"";
        assert_eq!(toml_mod_ids(text), vec!["create", "flywheel"]);
    }

    #[test]
    fn loader_compatibility() {
        let fabric = ModFileInfo { fabric: true, ..Default::default() };
        let forge = ModFileInfo { forge: true, ..Default::default() };
        assert!(works_on(&fabric, ModLoader::Quilt));
        assert!(!works_on(&fabric, ModLoader::Forge));
        assert!(works_on(&forge, ModLoader::NeoForge));
        assert!(!works_on(&forge, ModLoader::Fabric));
    }
}
