//! Says which of an instance's turned-on mods already have a release for another
//! Minecraft version, so someone knows whether moving to it is worth trying yet.
//! Modrinth mods are looked up by their file's hash, CurseForge mods by the versions
//! their project lists. Anything else can't be checked.

use super::curseforge as cf;
use super::mod_matching;
use crate::State;
use crate::state::{CachedEntry, ModLoader};
use serde::Serialize;
use serde::de::IgnoredAny;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Readiness {
    Ready,
    NotYet,
    /// Not from Modrinth or CurseForge, or the lookup failed.
    Unknown,
}

#[derive(Clone, Debug, Serialize)]
pub struct ModReadiness {
    pub name: String,
    pub readiness: Readiness,
}

#[derive(Clone, Debug, Serialize)]
pub struct VersionCheck {
    pub game_version: String,
    pub mods: Vec<ModReadiness>,
}

/// The hashes of `hashes` with a Modrinth release for this loader and game version.
async fn modrinth_ready(
    hashes: &[&str],
    loader: ModLoader,
    game_version: &str,
    state: &State,
) -> crate::Result<HashSet<String>> {
    if hashes.is_empty() {
        return Ok(HashSet::new());
    }
    let found: HashMap<String, IgnoredAny> = crate::util::fetch::fetch_json(
        reqwest::Method::POST,
        &format!("{}version_files/update", env!("MODRINTH_API_URL")),
        None,
        Some(serde_json::json!({
            "hashes": hashes,
            "algorithm": "sha1",
            "loaders": mod_matching::modrinth_loader_names(loader),
            "game_versions": [game_version],
        })),
        Some("/v2/version_files/update"),
        &state.api_semaphore,
        &state.pool,
    )
    .await?;
    Ok(found.into_keys().collect())
}

/// Whether a CurseForge project lists a file for this loader and game version.
/// Quilt runs Fabric mods, and a file that names no loader counts for any.
fn curseforge_ready(
    project: &cf::Project,
    loader: ModLoader,
    game_version: &str,
) -> bool {
    let wanted = [
        cf::loader_type(loader),
        (loader == ModLoader::Quilt).then_some(4),
    ];
    project.latest_files_indexes.iter().any(|index| {
        index.game_version == game_version
            && index
                .mod_loader
                .is_none_or(|found| wanted.contains(&Some(found)))
    })
}

pub async fn check(
    instance_id: &str,
    game_version: &str,
) -> crate::Result<VersionCheck> {
    let state = State::get().await?;
    let jars = mod_matching::mod_jars(instance_id, &state).await?;
    let on: Vec<_> =
        jars.jars.iter().filter(|(file, _)| file.enabled).collect();

    let hashes: Vec<&str> =
        on.iter().map(|(file, _)| file.sha1.as_str()).collect();
    let on_modrinth: HashSet<String> = CachedEntry::get_file_many(
        &hashes,
        None,
        &state.pool,
        &state.api_semaphore,
    )
    .await?
    .into_iter()
    .map(|file| file.hash)
    .collect();
    let modrinth_hashes: Vec<&str> = hashes
        .iter()
        .copied()
        .filter(|hash| on_modrinth.contains(*hash))
        .collect();
    let modrinth =
        modrinth_ready(&modrinth_hashes, jars.loader, game_version, &state)
            .await
            .inspect_err(|error| {
                tracing::warn!("Modrinth version check failed: {error}")
            })
            .ok();

    let origins = cf::origins(instance_id, &state).await?;
    let curseforge_ids: HashMap<&str, u64> = on
        .iter()
        .filter(|(file, _)| !on_modrinth.contains(&file.sha1))
        .filter_map(|(file, _)| {
            let (project, _) = origins.get(&file.relative_path)?;
            Some((
                file.relative_path.as_str(),
                mod_matching::curseforge_project_of(project)?,
            ))
        })
        .collect();
    let ids: Vec<u64> = curseforge_ids.values().copied().collect();
    let curseforge: Option<HashMap<u64, bool>> = if ids.is_empty() {
        Some(HashMap::new())
    } else {
        cf::fetch_projects_by_id(&ids, &state)
            .await
            .inspect_err(|error| {
                tracing::warn!("CurseForge version check failed: {error}")
            })
            .ok()
            .map(|projects| {
                projects
                    .iter()
                    .map(|project| {
                        (
                            project.id,
                            curseforge_ready(
                                project,
                                jars.loader,
                                game_version,
                            ),
                        )
                    })
                    .collect()
            })
    };

    let answer = |ready: Option<bool>| match ready {
        Some(true) => Readiness::Ready,
        Some(false) => Readiness::NotYet,
        None => Readiness::Unknown,
    };
    let mut mods: Vec<ModReadiness> = on
        .iter()
        .map(|(file, jar)| {
            let readiness = if on_modrinth.contains(&file.sha1) {
                answer(
                    modrinth.as_ref().map(|ready| ready.contains(&file.sha1)),
                )
            } else if let Some(id) =
                curseforge_ids.get(file.relative_path.as_str())
            {
                answer(
                    curseforge
                        .as_ref()
                        .and_then(|ready| ready.get(id).copied()),
                )
            } else {
                Readiness::Unknown
            };
            ModReadiness {
                name: jar
                    .as_ref()
                    .and_then(|jar| jar.name.clone())
                    .unwrap_or_else(|| file.file_name.clone()),
                readiness,
            }
        })
        .collect();
    mods.sort_by_cached_key(|item| item.name.to_lowercase());
    Ok(VersionCheck {
        game_version: game_version.to_string(),
        mods,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(indexes: &[(&str, Option<u32>)]) -> cf::Project {
        cf::Project {
            latest_files_indexes: indexes
                .iter()
                .map(|(game_version, mod_loader)| cf::LatestFileIndex {
                    game_version: game_version.to_string(),
                    mod_loader: *mod_loader,
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn a_curseforge_file_counts_only_for_its_loader_and_version() {
        let fabric = project(&[("1.21.5", Some(4)), ("1.21.4", Some(1))]);
        assert!(curseforge_ready(&fabric, ModLoader::Fabric, "1.21.5"));
        assert!(curseforge_ready(&fabric, ModLoader::Quilt, "1.21.5"));
        assert!(!curseforge_ready(&fabric, ModLoader::Forge, "1.21.5"));
        assert!(!curseforge_ready(&fabric, ModLoader::Fabric, "1.21.6"));
        let any_loader = project(&[("1.21.6", None)]);
        assert!(curseforge_ready(&any_loader, ModLoader::NeoForge, "1.21.6"));
    }
}
