//! Install mods published only as GitHub release assets.

use crate::util::fetch;
use crate::{ErrorKind, State};
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize)]
pub struct GhAsset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
    pub downloads: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct GhRelease {
    pub tag: String,
    pub name: String,
    pub prerelease: bool,
    pub published_at: Option<String>,
    pub html_url: String,
    pub assets: Vec<GhAsset>,
}

#[derive(Clone, Debug, Serialize)]
pub struct GhRepoReleases {
    /// Normalized `owner/repo`.
    pub repo: String,
    pub releases: Vec<GhRelease>,
}

#[derive(Deserialize)]
struct WireRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    published_at: Option<String>,
    html_url: String,
    #[serde(default)]
    assets: Vec<WireAsset>,
}

#[derive(Deserialize)]
struct WireAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    download_count: u64,
}

fn valid_part(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Accepts `owner/repo` or any `https://github.com/owner/repo/...` URL.
pub fn parse_repo(input: &str) -> crate::Result<(String, String)> {
    let trimmed = input.trim().trim_end_matches('/');
    let path = trimmed
        .strip_prefix("https://github.com/")
        .or_else(|| trimmed.strip_prefix("http://github.com/"))
        .or_else(|| trimmed.strip_prefix("github.com/"))
        .unwrap_or(trimmed);
    let mut parts = path.split('/');
    let owner = parts.next().unwrap_or_default();
    let repo = parts
        .next()
        .unwrap_or_default()
        .trim_end_matches(".git");
    if !valid_part(owner) || !valid_part(repo) {
        return Err(ErrorKind::InputError(
            "Enter a GitHub repository like owner/repo or its github.com link."
                .to_string(),
        )
        .into());
    }
    Ok((owner.to_string(), repo.to_string()))
}

fn is_installable_asset(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    (lower.ends_with(".jar") || lower.ends_with(".zip"))
        && !lower.ends_with("-sources.jar")
        && !lower.ends_with("-javadoc.jar")
        && !lower.ends_with("-dev.jar")
}

/// Lists recent releases of a GitHub repository that have `.jar`/`.zip`
/// assets, newest first.
#[tracing::instrument]
pub async fn get_releases(repo: &str) -> crate::Result<GhRepoReleases> {
    let (owner, name) = parse_repo(repo)?;
    let state = State::get().await?;
    let bytes = fetch::fetch_advanced(
        Method::GET,
        &format!("https://api.github.com/repos/{owner}/{name}/releases?per_page=20"),
        None,
        None,
        Some(("Accept", "application/vnd.github+json")),
        None,
        None,
        None,
        &state.api_semaphore,
        &state.pool,
    )
    .await
    .map_err(|e| {
        ErrorKind::InputError(format!(
            "Couldn't load releases for {owner}/{name}. Check the name and that the repository is public. ({e})"
        ))
    })?;
    let wire: Vec<WireRelease> = serde_json::from_slice(&bytes)?;
    let releases = wire
        .into_iter()
        .filter(|r| !r.draft)
        .map(|r| GhRelease {
            name: r
                .name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| r.tag_name.clone()),
            tag: r.tag_name,
            prerelease: r.prerelease,
            published_at: r.published_at,
            html_url: r.html_url,
            assets: r
                .assets
                .into_iter()
                .filter(|a| is_installable_asset(&a.name))
                .map(|a| GhAsset {
                    name: a.name,
                    download_url: a.browser_download_url,
                    size: a.size,
                    downloads: a.download_count,
                })
                .collect(),
        })
        .filter(|r| !r.assets.is_empty())
        .collect();
    Ok(GhRepoReleases {
        repo: format!("{owner}/{name}"),
        releases,
    })
}

/// Downloads a release asset from `repo` and installs it into an instance.
/// Only URLs that belong to that repository's releases are accepted.
#[tracing::instrument]
pub async fn install_asset(
    instance_id: &str,
    repo: &str,
    download_url: &str,
) -> crate::Result<String> {
    let (owner, name) = parse_repo(repo)?;
    let prefix = format!("https://github.com/{owner}/{name}/releases/download/");
    let Some(rest) = download_url.strip_prefix(&prefix) else {
        return Err(ErrorKind::InputError(
            "That download doesn't belong to this repository's releases."
                .to_string(),
        )
        .into());
    };
    let file_name = rest.rsplit('/').next().unwrap_or_default();
    let file_name = urlencoding::decode(file_name)
        .map(|s| s.into_owned())
        .unwrap_or_else(|_| file_name.to_string());
    if !is_installable_asset(&file_name) {
        return Err(ErrorKind::InputError(
            "Only .jar and .zip release files can be installed.".to_string(),
        )
        .into());
    }

    let state = State::get().await?;
    let bytes = fetch::fetch(
        download_url,
        None,
        None,
        None,
        &state.fetch_semaphore,
        &state.pool,
    )
    .await?;
    crate::api::instance::add_project_bytes_public(
        instance_id,
        &file_name,
        bytes,
        None,
        None,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_repo_forms() {
        for input in [
            "CaffeineMC/sodium",
            "https://github.com/CaffeineMC/sodium",
            "https://github.com/CaffeineMC/sodium/releases",
            "github.com/CaffeineMC/sodium.git",
        ] {
            assert_eq!(
                parse_repo(input).unwrap(),
                ("CaffeineMC".to_string(), "sodium".to_string())
            );
        }
        assert!(parse_repo("not a repo").is_err());
        assert!(parse_repo("../etc").is_err());
    }
}
