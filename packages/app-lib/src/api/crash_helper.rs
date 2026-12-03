//! Ouro crash helper: reads an instance's newest crash report (or its latest
//! log) after Minecraft exits and explains the most likely cause in plain
//! English, with the mods involved and a suggested fix.

use crate::state::instances::adapters::sqlite;
use crate::{ErrorKind, State};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

#[derive(Clone, Debug, Serialize)]
pub struct CrashCause {
    pub title: String,
    pub detail: String,
    pub fix: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct CrashAnalysis {
    /// The file the analysis was based on.
    pub source_file: PathBuf,
    pub causes: Vec<CrashCause>,
    /// Mod IDs or names the crash points at.
    pub mods: Vec<String>,
    /// A short excerpt of the most relevant lines.
    pub excerpt: Vec<String>,
}

const MAX_READ_BYTES: u64 = 4 * 1024 * 1024;

fn push_unique(list: &mut Vec<String>, value: &str) {
    let value = value.trim().trim_matches(|c| c == '\'' || c == '"' || c == ',');
    if !value.is_empty()
        && value.len() < 80
        && !list.iter().any(|v| v.eq_ignore_ascii_case(value))
    {
        list.push(value.to_string());
    }
}

/// Text after `marker` on the same line, up to the first whitespace.
fn word_after<'a>(line: &'a str, marker: &str) -> Option<&'a str> {
    let rest = &line[line.find(marker)? + marker.len()..];
    rest.split_whitespace().next()
}

/// Analyzes crash text. Public for tests.
pub fn analyze_text(text: &str) -> (Vec<CrashCause>, Vec<String>, Vec<String>) {
    let mut causes = Vec::new();
    let mut mods = Vec::new();
    let mut excerpt = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let lower = text.to_ascii_lowercase();

    // Forge / NeoForge: "Suspected Mods:" block.
    for (i, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("Suspected Mod") {
            excerpt.push(line.trim().to_string());
            for next in lines.iter().skip(i + 1).take(8) {
                let t = next.trim();
                if t.is_empty() || t.starts_with("Stacktrace") {
                    break;
                }
                excerpt.push(t.to_string());
                let name = t.split(['(', ',']).next().unwrap_or(t);
                if !name.eq_ignore_ascii_case("none") {
                    push_unique(&mut mods, name);
                }
            }
        }
        if let Some(m) = word_after(line, "-- Mod loading issue for: ") {
            push_unique(&mut mods, m);
            excerpt.push(line.trim().to_string());
        }
        // Mixin failures name the mod responsible.
        if line.contains("Mixin apply") || line.contains("mixin") && line.contains("failed") {
            if let Some(m) = word_after(line, "for mod ") {
                push_unique(&mut mods, m);
            }
            if let Some(m) = word_after(line, "from mod ") {
                push_unique(&mut mods, m);
            }
            if excerpt.len() < 12 {
                excerpt.push(line.trim().to_string());
            }
        }
        // Fabric/Quilt dependency resolution: "- Mod 'Name' (id) 1.0 requires ..."
        let t = line.trim_start();
        if (t.starts_with("- Mod '") || t.starts_with("- Mod \""))
            && (t.contains("requires") || t.contains("is incompatible") || t.contains("conflicts"))
        {
            if let Some(start) = t.find('(')
                && let Some(end) = t[start..].find(')')
            {
                push_unique(&mut mods, &t[start + 1..start + end]);
            }
            if excerpt.len() < 12 {
                excerpt.push(t.to_string());
            }
        }
    }

    if lower.contains("incompatible mod set")
        || lower.contains("incompatible mods found")
        || lower.contains("missing or unsupported mandatory dependencies")
        || lower.contains("requires any version of")
        || lower.contains("requires version")
    {
        let mut detail = "A mod needs another mod (or a different version of one) that isn't installed, or two mods don't work together.".to_string();
        if lower.contains("fabric-api") || lower.contains("fabric api") {
            detail.push_str(" Fabric API is mentioned; many Fabric mods need it.");
        }
        causes.push(CrashCause {
            title: "Missing or incompatible mod".to_string(),
            detail,
            fix: "Install the missing dependency, or update/remove the mods listed below. On the Content page, “Check mods” can spot duplicates and wrong-loader mods.".to_string(),
        });
    }
    if lower.contains("duplicatemodsfoundexception")
        || lower.contains("duplicate mods")
        || lower.contains("found duplicate mods")
        || lower.contains("duplicate mod")
    {
        causes.push(CrashCause {
            title: "The same mod is installed twice".to_string(),
            detail: "Two files provide the same mod (often an old and a new version).".to_string(),
            fix: "Remove the older copy. “Check mods” on the Content page lists duplicates.".to_string(),
        });
    }
    if lower.contains("unsupportedclassversionerror")
        || lower.contains("has been compiled by a more recent version of the java runtime")
    {
        causes.push(CrashCause {
            title: "Java is too old for this version".to_string(),
            detail: "Minecraft or a mod needs a newer Java than the one being used.".to_string(),
            fix: "In the instance settings under Java, let Ouro pick Java automatically (Minecraft 1.20.5+ needs Java 21).".to_string(),
        });
    }
    if lower.contains("java.lang.outofmemoryerror") || lower.contains("out of memory") {
        causes.push(CrashCause {
            title: "Minecraft ran out of memory".to_string(),
            detail: "The game used all the memory (RAM) it was allowed.".to_string(),
            fix: "Give the instance more memory in its settings (big modpacks usually need 6–8 GB), or remove heavy mods.".to_string(),
        });
    }
    if lower.contains("could not reserve enough space for object heap")
        || lower.contains("could not create the java virtual machine")
    {
        causes.push(CrashCause {
            title: "Java couldn't start with this much memory".to_string(),
            detail: "The memory setting is higher than your PC can give, or a 32-bit Java is being used.".to_string(),
            fix: "Lower the instance's memory a little, and make sure a 64-bit Java is selected.".to_string(),
        });
    }
    if lower.contains("mixin apply") && causes.is_empty() {
        causes.push(CrashCause {
            title: "A mod failed to load into the game".to_string(),
            detail: "A mod tried to change Minecraft's code and failed, usually because it's made for a different Minecraft or loader version.".to_string(),
            fix: "Update the mod listed below, or remove it to check if the game starts.".to_string(),
        });
    }
    if lower.contains("nosuchmethoderror")
        || lower.contains("nosuchfielderror")
        || lower.contains("noclassdeffounderror")
        || lower.contains("classnotfoundexception")
    {
        if causes.is_empty() {
            causes.push(CrashCause {
                title: "A mod doesn't match this version".to_string(),
                detail: "Something tried to use code that doesn't exist in this setup, usually a mod made for another Minecraft version or missing one of its dependencies.".to_string(),
                fix: "Update the mods listed below (or all mods), and check each mod supports this Minecraft version.".to_string(),
            });
        }
    }
    if causes.is_empty() && (lower.contains("---- minecraft crash report ----") || lower.contains("exception")) {
        causes.push(CrashCause {
            title: "Minecraft crashed".to_string(),
            detail: "Ouro couldn't pin down a single cause.".to_string(),
            fix: if mods.is_empty() {
                "If you recently added or updated mods, roll back with a snapshot or remove the newest ones.".to_string()
            } else {
                "The mods listed below were involved. Try updating or removing them, or roll back with a snapshot.".to_string()
            },
        });
    }

    // Fallback excerpt: the first exception line and its cause.
    if excerpt.is_empty() {
        for line in &lines {
            let t = line.trim();
            if t.starts_with("Description:") || t.contains("Exception:") || t.starts_with("Caused by:") {
                excerpt.push(t.chars().take(220).collect());
                if excerpt.len() >= 4 {
                    break;
                }
            }
        }
    }
    excerpt.truncate(12);
    mods.truncate(10);
    (causes, mods, excerpt)
}

fn newest_file_in(dir: &Path, since: SystemTime) -> Option<PathBuf> {
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        let Ok(modified) = meta.modified() else { continue };
        if meta.is_file() && modified >= since && best.as_ref().is_none_or(|(t, _)| modified > *t) {
            best = Some((modified, entry.path()));
        }
    }
    best.map(|(_, p)| p)
}

fn read_capped(path: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    if len > MAX_READ_BYTES {
        use std::io::{Seek, SeekFrom};
        file.seek(SeekFrom::Start(len - MAX_READ_BYTES))?;
    }
    let mut bytes = Vec::new();
    file.take(MAX_READ_BYTES).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Looks for a crash from the last `within_minutes` minutes and explains it.
/// Returns `None` when there's no sign of a crash.
#[tracing::instrument]
pub async fn analyze_recent_crash(
    instance_id: &str,
    within_minutes: u64,
) -> crate::Result<Option<CrashAnalysis>> {
    let state = State::get().await?;
    let instance = sqlite::instance_rows::get_instance_by_id(instance_id, &state.pool)
        .await?
        .ok_or_else(|| ErrorKind::InputError(format!("No instance with ID {instance_id}")))?;
    let dir = state.directories.instances_dir().join(&instance.path);
    let since = SystemTime::now() - Duration::from_secs(within_minutes.max(1) * 60);

    tokio::task::spawn_blocking(move || -> crate::Result<Option<CrashAnalysis>> {
        // Prefer a fresh crash report; fall back to the latest log if it shows a crash.
        let report = newest_file_in(&dir.join("crash-reports"), since);
        let source = match report {
            Some(path) => path,
            None => {
                let log = dir.join("logs").join("latest.log");
                let fresh = std::fs::metadata(&log)
                    .and_then(|m| m.modified())
                    .is_ok_and(|t| t >= since);
                if !fresh {
                    return Ok(None);
                }
                log
            }
        };
        let text = read_capped(&source)?;
        let lower = text.to_ascii_lowercase();
        let looks_crashed = source.parent().is_some_and(|p| p.ends_with("crash-reports"))
            || lower.contains("---- minecraft crash report ----")
            || lower.contains("game crashed")
            || lower.contains("incompatible mod set")
            || lower.contains("exception in thread \"main\"")
            || lower.contains("outofmemoryerror");
        if !looks_crashed {
            return Ok(None);
        }
        let (causes, mods, excerpt) = analyze_text(&text);
        Ok(Some(CrashAnalysis {
            source_file: source,
            causes,
            mods,
            excerpt,
        }))
    })
    .await
    .map_err(|e| ErrorKind::LauncherError(e.to_string()))?
}

#[cfg(test)]
mod tests {
    use super::analyze_text;

    #[test]
    fn forge_suspected_mods() {
        let text = "---- Minecraft Crash Report ----\nDescription: Ticking entity\n\nSuspected Mods:\n\tCreate (create), Version: 0.5.1\n\t\tIssue tracker URL: x\n\nStacktrace:\n";
        let (causes, mods, _) = analyze_text(text);
        assert!(mods.iter().any(|m| m == "Create"));
        assert!(!causes.is_empty());
    }

    #[test]
    fn fabric_missing_dependency() {
        let text = "Incompatible mods found!\n - Mod 'Sodium Extra' (sodium-extra) 0.5 requires any version of sodium, which is missing!\n";
        let (causes, mods, _) = analyze_text(text);
        assert_eq!(causes[0].title, "Missing or incompatible mod");
        assert!(mods.contains(&"sodium-extra".to_string()));
    }

    #[test]
    fn java_too_old() {
        let (causes, _, _) = analyze_text("java.lang.UnsupportedClassVersionError: x has been compiled by a more recent version of the Java Runtime");
        assert_eq!(causes[0].title, "Java is too old for this version");
    }

    #[test]
    fn out_of_memory() {
        let (causes, _, _) = analyze_text("Exception in thread \"main\" java.lang.OutOfMemoryError: Java heap space");
        assert!(causes.iter().any(|c| c.title.contains("memory")));
    }
}
