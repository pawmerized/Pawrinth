//! Files that CurseForge only offers on its website, found where their authors also
//! publish them: on Modrinth, or in the releases of the GitHub repository their CurseForge
//! page links to. Only a copy identical to CurseForge's file counts.

use super::curseforge::{HASH_SHA1, Project, ProjectFile};
use crate::State;
use crate::state::{CacheBehaviour, CachedEntry};
use crate::util::fetch;
use bytes::Bytes;
use futures::StreamExt;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long a file that wasn't found isn't looked for again. GitHub only answers 60
/// requests an hour without an account.
const LOOK_AGAIN_AFTER: Duration = Duration::from_secs(60 * 60);
/// GitHub gives no SHA-1, so a file there has to be downloaded to compare it.
const MAX_COMPARED: usize = 3;
const MAX_CONCURRENT_LOOKUPS: usize = 4;

struct Lookup {
    url: Option<String>,
    at: Instant,
}

/// Earlier answers, by SHA-1.
static LOOKUPS: LazyLock<Mutex<HashMap<String, Lookup>>> =
    LazyLock::new(Mutex::default);

struct Wanted {
    file_id: u64,
    sha1: String,
    size: u64,
    repository: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    size: u64,
    browser_download_url: String,
}

/// Where each file can be downloaded, by file id. Files found nowhere are left out.
pub(super) async fn find(
    files: &[(&Project, &ProjectFile)],
    state: &State,
) -> HashMap<u64, String> {
    let mut found = HashMap::new();
    let mut unknown = Vec::new();
    {
        let lookups = LOOKUPS.lock().unwrap_or_else(PoisonError::into_inner);
        for (project, file) in files {
            let Some(sha1) = sha1_of(file) else { continue };
            match lookups.get(&sha1) {
                Some(Lookup { url: Some(url), .. }) => {
                    found.insert(file.id, url.clone());
                }
                Some(lookup) if lookup.at.elapsed() < LOOK_AGAIN_AFTER => {}
                _ => unknown.push(Wanted {
                    file_id: file.id,
                    sha1,
                    size: file.file_length,
                    repository: project
                        .links
                        .source_url
                        .as_deref()
                        .and_then(github_repository),
                }),
            }
        }
    }
    if unknown.is_empty() {
        return found;
    }

    let hashes: Vec<String> =
        unknown.iter().map(|file| file.sha1.clone()).collect();
    let mut on_modrinth = match on_modrinth(&hashes, state).await {
        Ok(on_modrinth) => on_modrinth,
        // Most likely offline, which says nothing about the files, so nothing is remembered.
        Err(error) => {
            tracing::warn!("Could not look for files on Modrinth: {error}");
            return found;
        }
    };
    let lookups: Vec<_> = unknown
        .into_iter()
        .map(|file| {
            let url = on_modrinth.remove(&file.sha1);
            async move {
                let url = match (url, &file.repository) {
                    (None, Some(repository)) => on_github(
                        repository, &file, state,
                    )
                    .await
                    .unwrap_or_else(|error| {
                        tracing::warn!(
                            "Could not look for a file in {repository}: {error}"
                        );
                        None
                    }),
                    (url, _) => url,
                };
                (file, url)
            }
        })
        .collect();
    let answers: Vec<(Wanted, Option<String>)> = futures::stream::iter(lookups)
        .buffer_unordered(MAX_CONCURRENT_LOOKUPS)
        .collect()
        .await;

    let mut lookups = LOOKUPS.lock().unwrap_or_else(PoisonError::into_inner);
    for (file, url) in answers {
        if let Some(url) = &url {
            found.insert(file.file_id, url.clone());
        }
        let at = Instant::now();
        lookups.insert(file.sha1, Lookup { url, at });
    }
    found
}

/// Downloads from a place `find` gave. Whoever keeps the file checks it's CurseForge's.
pub(super) async fn download(url: &str, state: &State) -> crate::Result<Bytes> {
    fetch::fetch_with_client(
        url,
        None,
        None,
        None,
        &state.fetch_semaphore,
        &state.pool,
        &fetch::REQWEST_CLIENT,
    )
    .await
}

/// Whether this is a file on Modrinth, or in a GitHub repository's releases.
pub(super) fn is_author_download(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|url| {
        url.scheme() == "https"
            && match url.host_str() {
                Some("cdn.modrinth.com") => true,
                Some("github.com") => {
                    url.path().contains("/releases/download/")
                }
                _ => false,
            }
    })
}

fn sha1_of(file: &ProjectFile) -> Option<String> {
    file.hashes
        .iter()
        .find(|hash| hash.algo == HASH_SHA1)
        .map(|hash| hash.value.to_ascii_lowercase())
}

async fn on_modrinth(
    hashes: &[String],
    state: &State,
) -> crate::Result<HashMap<String, String>> {
    let hashes: Vec<&str> = hashes.iter().map(String::as_str).collect();
    // The default behaviour answers "no such file" when Modrinth can't be reached.
    let fresh = Some(CacheBehaviour::MustRevalidate);
    let versions: Vec<String> = CachedEntry::get_file_many(
        &hashes,
        fresh,
        &state.pool,
        &state.api_semaphore,
    )
    .await?
    .into_iter()
    .map(|file| file.version_id)
    .collect();
    let versions: Vec<&str> = versions.iter().map(String::as_str).collect();
    Ok(CachedEntry::get_version_many(
        &versions,
        fresh,
        &state.pool,
        &state.api_semaphore,
    )
    .await?
    .into_iter()
    .flat_map(|version| version.files)
    .filter(|file| is_author_download(&file.url))
    .filter_map(|mut file| Some((file.hashes.remove("sha1")?, file.url)))
    .collect())
}

async fn on_github(
    repository: &str,
    file: &Wanted,
    state: &State,
) -> crate::Result<Option<String>> {
    // shortcut: only the newest 100 releases, read more pages if older files are missed.
    let api = format!(
        "https://api.github.com/repos/{repository}/releases?per_page=100"
    );
    let releases: Vec<Release> =
        serde_json::from_slice(&download(&api, state).await?)?;
    for url in same_size(releases, file.size) {
        let bytes = download(&url, state).await?;
        if sha1_smol::Sha1::from(&bytes).digest().to_string() == file.sha1 {
            return Ok(Some(url));
        }
    }
    Ok(None)
}

fn same_size(releases: Vec<Release>, size: u64) -> Vec<String> {
    releases
        .into_iter()
        .flat_map(|release| release.assets)
        .filter(|asset| asset.size == size)
        .map(|asset| asset.browser_download_url)
        .filter(|url| is_author_download(url))
        .take(MAX_COMPARED)
        .collect()
}

/// `owner/name` from a link to a repository or to any page inside it.
fn github_repository(link: &str) -> Option<String> {
    let url = url::Url::parse(link).ok()?;
    if !matches!(url.host_str()?, "github.com" | "www.github.com") {
        return None;
    }
    let mut parts = url.path_segments()?;
    let (owner, name) = (parts.next()?, parts.next()?);
    let name = name.strip_suffix(".git").unwrap_or(name);
    [owner, name]
        .iter()
        .all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        })
        .then(|| format!("{owner}/{name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repository_is_read_from_the_links_authors_use() {
        for link in [
            "https://github.com/tr7zw/EntityCulling",
            "https://github.com/tr7zw/EntityCulling/",
            "http://www.github.com/tr7zw/EntityCulling.git",
            "https://github.com/tr7zw/EntityCulling/tree/1.21?tab=readme",
        ] {
            assert_eq!(
                github_repository(link).as_deref(),
                Some("tr7zw/EntityCulling"),
                "{link}"
            );
        }
        for link in [
            "https://github.com/tr7zw",
            "https://github.com/",
            "https://gitlab.com/tr7zw/EntityCulling",
            "https://github.com.example.org/tr7zw/EntityCulling",
            "https://github.com/tr7zw/..%2Fsecret",
            "not a link",
        ] {
            assert_eq!(github_repository(link), None, "{link}");
        }
    }

    #[test]
    fn only_modrinth_and_github_releases_are_downloaded_from() {
        assert!(is_author_download(
            "https://cdn.modrinth.com/data/a/versions/b/c.jar"
        ));
        assert!(is_author_download(
            "https://github.com/a/b/releases/download/1.0/c.jar"
        ));
        for url in [
            "http://cdn.modrinth.com/data/a/versions/b/c.jar",
            "https://github.com/a/b/raw/main/c.jar",
            "https://cdn.modrinth.com.example.org/c.jar",
            "https://example.org/releases/download/c.jar",
        ] {
            assert!(!is_author_download(url), "{url}");
        }
    }

    #[test]
    fn only_files_of_the_same_size_are_compared() {
        let releases: Vec<Release> = serde_json::from_str(
            r#"[
                { "tag_name": "2", "assets": [
                    { "name": "a.jar", "size": 5, "browser_download_url": "https://github.com/a/b/releases/download/2/a.jar" },
                    { "name": "b.jar", "size": 7, "browser_download_url": "https://github.com/a/b/releases/download/2/b.jar" }
                ] },
                { "tag_name": "1", "assets": [
                    { "name": "a.jar", "size": 7, "browser_download_url": "https://example.org/a.jar" }
                ] }
            ]"#,
        )
        .unwrap();
        assert_eq!(
            same_size(releases, 7),
            ["https://github.com/a/b/releases/download/2/b.jar"]
        );
    }
}
