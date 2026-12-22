//! Finds the mod that makes an instance crash by halving the turned-on mods until one is
//! left. Each step turns on half of the mods still suspected, plus whatever those need,
//! and someone starts the game and says whether it crashed. The first step turns every
//! mod off, to rule out a crash that has nothing to do with mods.
//!
//! The search is saved to a file, so it survives Pawrinth closing. Whatever happens,
//! exactly the mods that were on when it started are on again at the end.

use super::mod_matching::{self, ModJars};
use super::world_backups::instance_folder;
use crate::ErrorKind;
use crate::State;
use crate::state::instances::adapters::sqlite::content_rows;
use crate::state::instances::commands::toggle_disable_project;
use anyhow::bail;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

const SEARCHES_FOLDER: &str = "mod-searches";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Finding {
    /// The game crashes with this mod and what it needs.
    Mod { path: String },
    /// The game crashed with every mod turned off.
    NotMods,
    /// It worked with each half, so the crash needs mods from both.
    NotFound,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Search {
    /// On when the search started. Exactly these are on again at the end.
    started_on: Vec<String>,
    /// Still possibly the cause, mods before the ones that need them.
    suspects: Vec<String>,
    /// On for the launch being tried.
    testing: Vec<String>,
    step: u32,
    names: BTreeMap<String, String>,
    /// The turned-on mods each mod needs.
    needs: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SearchStatus {
    /// 0 is the launch with every mod off.
    pub step: u32,
    pub turned_on: usize,
    pub total: usize,
    pub suspects: usize,
    /// About how many more launches it takes.
    pub steps_left: u32,
    /// Set once the search has ended and every mod is back as it was.
    pub finding: Option<FindingReport>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FindingReport {
    #[serde(flatten)]
    pub finding: Finding,
    pub name: Option<String>,
    /// The mods the found mod needs, which were on with it.
    pub needs: Vec<String>,
}

fn search_file(state: &State, instance_id: &str) -> PathBuf {
    state
        .directories
        .config_dir
        .join(SEARCHES_FOLDER)
        .join(format!("{}.json", instance_folder(instance_id)))
}

async fn load(
    state: &State,
    instance_id: &str,
) -> crate::Result<Option<Search>> {
    match tokio::fs::read(search_file(state, instance_id)).await {
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

async fn save(
    state: &State,
    instance_id: &str,
    search: &Search,
) -> crate::Result<()> {
    let file = search_file(state, instance_id);
    if let Some(folder) = file.parent() {
        tokio::fs::create_dir_all(folder).await?;
    }
    crate::util::io::write(&file, serde_json::to_vec(search)?).await?;
    Ok(())
}

/// Every mod listed and every mod those need, in the order of `order`.
fn with_needs(
    mods: &[String],
    needs: &BTreeMap<String, Vec<String>>,
    order: &[String],
) -> Vec<String> {
    let mut wanted: HashSet<&str> = HashSet::new();
    let mut pending: Vec<&str> = mods.iter().map(String::as_str).collect();
    while let Some(path) = pending.pop() {
        if wanted.insert(path) {
            pending.extend(
                needs.get(path).into_iter().flatten().map(String::as_str),
            );
        }
    }
    order
        .iter()
        .filter(|path| wanted.contains(path.as_str()))
        .cloned()
        .collect()
}

/// Mods after the ones they need, so a first half never needs anything from the second.
fn needs_first(
    mods: &[String],
    needs: &BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    fn visit(
        path: &str,
        needs: &BTreeMap<String, Vec<String>>,
        seen: &mut HashSet<String>,
        order: &mut Vec<String>,
    ) {
        if !seen.insert(path.to_string()) {
            return;
        }
        for needed in needs.get(path).into_iter().flatten() {
            visit(needed, needs, seen, order);
        }
        order.push(path.to_string());
    }
    let mut seen = HashSet::new();
    let mut order = Vec::with_capacity(mods.len());
    for path in mods {
        visit(path, needs, &mut seen, &mut order);
    }
    order
}

/// Launches left at most, counting the one with only the last suspect on.
fn steps_left(suspects: usize) -> u32 {
    usize::BITS - suspects.saturating_sub(1).leading_zeros() + 1
}

/// Picks the next half to try, or ends the search when no mod is left. The last suspect
/// gets a launch of its own, so a crash that needs two mods isn't blamed on it.
fn next(search: &mut Search) -> Option<Finding> {
    let half = match search.suspects.as_slice() {
        [] => return Some(Finding::NotFound),
        [only] => std::slice::from_ref(only),
        all => &all[..all.len() / 2],
    };
    search.testing = with_needs(half, &search.needs, &search.started_on);
    search.step += 1;
    None
}

/// Narrows the suspects by what the last launch did, and picks the next half.
fn answer_step(search: &mut Search, crashed: bool) -> Option<Finding> {
    if search.step == 0 {
        if crashed {
            return Some(Finding::NotMods);
        }
        return next(search);
    }
    let tried: HashSet<&String> = search.testing.iter().collect();
    let before = search.suspects.len();
    search
        .suspects
        .retain(|path| tried.contains(path) == crashed);
    if let [only] = search.suspects.as_slice()
        && crashed
        && search.testing
            == with_needs(
                std::slice::from_ref(only),
                &search.needs,
                &search.started_on,
            )
    {
        return Some(Finding::Mod { path: only.clone() });
    }
    if search.suspects.len() == before {
        return Some(Finding::NotFound);
    }
    next(search)
}

async fn apply(
    instance_id: &str,
    search: &Search,
    on: &[String],
    state: &State,
) -> crate::Result<()> {
    let on: HashSet<&String> = on.iter().collect();
    let enabled_now: HashSet<String> =
        content_rows::get_instance_files(instance_id, &state.pool)
            .await?
            .into_iter()
            .filter(|file| file.enabled)
            .map(|file| file.relative_path)
            .collect();
    let mut failed = Vec::new();
    // shortcut: one content change per mod, measured at about 20 ms plus hashing the
    // file three times (30 ms for a 4 MB mod in a release build), so 300 mods take
    // 10 to 15 seconds; a batch toggle in content_mutation would cut that.
    for path in &search.started_on {
        if on.contains(path) == enabled_now.contains(path) {
            continue;
        }
        if let Err(error) = toggle_disable_project(
            instance_id,
            path,
            Some(on.contains(path)),
            state,
        )
        .await
        {
            tracing::warn!(
                "Couldn't switch {path} for the mod search: {error}"
            );
            failed.push(search.names.get(path).unwrap_or(path).clone());
        }
    }
    let _ = crate::event::emit::emit_instance(
        instance_id,
        crate::event::InstancePayloadType::Edited,
    )
    .await;
    if !failed.is_empty() {
        bail!(ErrorKind::InputError(format!(
            "couldn't switch {}",
            failed.join(", ")
        )));
    }
    Ok(())
}

fn status(search: &Search, finding: Option<Finding>) -> SearchStatus {
    let name = |path: &String| search.names.get(path).unwrap_or(path).clone();
    SearchStatus {
        step: search.step,
        turned_on: search.testing.len(),
        total: search.started_on.len(),
        suspects: search.suspects.len(),
        steps_left: steps_left(search.suspects.len()),
        finding: finding.map(|finding| {
            let (found, needs) = match &finding {
                Finding::Mod { path } => (
                    Some(name(path)),
                    search
                        .needs
                        .get(path)
                        .into_iter()
                        .flatten()
                        .map(name)
                        .collect(),
                ),
                _ => (None, Vec::new()),
            };
            FindingReport {
                finding,
                name: found,
                needs,
            }
        }),
    }
}

/// Turns every mod that was on back on and forgets the search. A mod that can't be
/// switched back is named in the error, and the search is still over.
async fn finish(
    instance_id: &str,
    search: &Search,
    finding: Option<Finding>,
    state: &State,
) -> crate::Result<SearchStatus> {
    let restored = apply(instance_id, search, &search.started_on, state).await;
    tokio::fs::remove_file(search_file(state, instance_id)).await?;
    restored?;
    Ok(status(search, finding))
}

fn plan(jars: &ModJars) -> Search {
    let on: Vec<_> =
        jars.jars.iter().filter(|(file, _)| file.enabled).collect();
    let mut providers: HashMap<&str, &str> = HashMap::new();
    for (file, jar) in &on {
        for id in jar
            .iter()
            .flat_map(|jar| jar.mod_ids.iter().chain(&jar.bundled_ids))
        {
            providers
                .entry(id.as_str())
                .or_insert(file.relative_path.as_str());
        }
    }
    let mut names = BTreeMap::new();
    let mut needs = BTreeMap::new();
    for (file, jar) in &on {
        let path = &file.relative_path;
        names.insert(
            path.clone(),
            jar.as_ref()
                .and_then(|jar| jar.name.clone())
                .unwrap_or_else(|| file.file_name.clone()),
        );
        let needed: Vec<String> = jar
            .iter()
            .flat_map(|jar| jar.requirements(jars.loader))
            .filter_map(|id| providers.get(id).copied())
            .filter(|provider| *provider != path.as_str())
            .map(str::to_string)
            .collect();
        if !needed.is_empty() {
            needs.insert(path.clone(), needed);
        }
    }
    let started_on: Vec<String> = on
        .iter()
        .map(|(file, _)| file.relative_path.clone())
        .collect();
    let suspects = needs_first(&started_on, &needs);
    Search {
        started_on: suspects.clone(),
        suspects,
        testing: Vec::new(),
        step: 0,
        names,
        needs,
    }
}

async fn ensure_stopped(instance_id: &str, state: &State) -> crate::Result<()> {
    if crate::state::instance_has_running_process(instance_id, state).await? {
        bail!(ErrorKind::InputError(
            "close Minecraft first, so its mods can be switched".to_string()
        ));
    }
    Ok(())
}

/// The search going on for an instance, if there is one.
pub async fn current(instance_id: &str) -> crate::Result<Option<SearchStatus>> {
    let state = State::get().await?;
    Ok(load(&state, instance_id)
        .await?
        .map(|search| status(&search, None)))
}

/// Starts a search with every mod off. An instance that has one already carries on.
pub async fn start(instance_id: &str) -> crate::Result<SearchStatus> {
    let state = State::get().await?;
    if let Some(search) = load(&state, instance_id).await? {
        return Ok(status(&search, None));
    }
    ensure_stopped(instance_id, &state).await?;
    let Some(metadata) = crate::api::instance::get(instance_id).await? else {
        bail!(ErrorKind::InputError("unknown instance".to_string()));
    };
    if metadata.content_locked || metadata.shared_instance.is_some() {
        bail!(ErrorKind::InputError(
            "this instance's content can't be changed here".to_string()
        ));
    }
    let search = plan(&mod_matching::mod_jars(instance_id, &state).await?);
    if search.started_on.len() < 2 {
        bail!(ErrorKind::InputError(
            "turn on at least two mods to search among".to_string()
        ));
    }
    save(&state, instance_id, &search).await?;
    apply(instance_id, &search, &[], &state).await?;
    Ok(status(&search, None))
}

/// Records whether the game crashed with the mods that were on, and turns on the next
/// half, or ends the search.
pub async fn answer(
    instance_id: &str,
    crashed: bool,
) -> crate::Result<SearchStatus> {
    let state = State::get().await?;
    let Some(mut search) = load(&state, instance_id).await? else {
        bail!(ErrorKind::InputError("no search is going on".to_string()));
    };
    ensure_stopped(instance_id, &state).await?;
    if let Some(finding) = answer_step(&mut search, crashed) {
        return finish(instance_id, &search, Some(finding), &state).await;
    }
    save(&state, instance_id, &search).await?;
    apply(instance_id, &search, &search.testing, &state).await?;
    Ok(status(&search, None))
}

/// Ends a search early, turning every mod that was on back on.
pub async fn stop(instance_id: &str) -> crate::Result<()> {
    let state = State::get().await?;
    if let Some(search) = load(&state, instance_id).await? {
        ensure_stopped(instance_id, &state).await?;
        finish(instance_id, &search, None, &state).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    fn search(mods: &[&str], needs: &[(&str, &[&str])]) -> Search {
        let needs: BTreeMap<String, Vec<String>> = needs
            .iter()
            .map(|(path, needed)| (path.to_string(), paths(needed)))
            .collect();
        let suspects = needs_first(&paths(mods), &needs);
        Search {
            started_on: suspects.clone(),
            suspects,
            testing: Vec::new(),
            step: 0,
            names: BTreeMap::new(),
            needs,
        }
    }

    /// Runs a search where the game crashes whenever every mod in `culprits` is on.
    fn run(mut search: Search, culprits: &[&str]) -> Finding {
        let mut crashed = false;
        loop {
            if let Some(finding) = answer_step(&mut search, crashed) {
                return finding;
            }
            assert!(search.step < 20, "the search doesn't end");
            for path in &search.testing {
                for needed in search.needs.get(path).into_iter().flatten() {
                    assert!(
                        search.testing.contains(needed),
                        "{path} lacks {needed}"
                    );
                }
            }
            crashed = culprits.iter().all(|culprit| {
                search.testing.iter().any(|path| path == culprit)
            });
        }
    }

    #[test]
    fn every_mod_can_be_found() {
        let mods = ["api", "a", "b", "c", "d", "e", "lib", "f"];
        let needs: &[(&str, &[&str])] =
            &[("a", &["api"]), ("c", &["api", "lib"]), ("f", &["lib"])];
        for culprit in mods {
            assert_eq!(
                run(search(&mods, needs), &[culprit]),
                Finding::Mod {
                    path: culprit.to_string()
                },
                "{culprit}"
            );
        }
    }

    #[test]
    fn a_crash_that_needs_two_mods_is_not_blamed_on_one() {
        for culprits in [["a", "b"], ["a", "c"], ["x", "y"]] {
            assert_eq!(
                run(search(&["a", "x", "b", "y", "c"], &[]), &culprits),
                Finding::NotFound,
                "{culprits:?}"
            );
        }
    }

    #[test]
    fn a_crash_without_mods_is_not_blamed_on_one() {
        let mut search = search(&["a", "b"], &[]);
        assert_eq!(answer_step(&mut search, true), Some(Finding::NotMods));
    }

    #[test]
    fn needed_mods_come_first() {
        let order = needs_first(
            &paths(&["app", "lib", "api"]),
            &BTreeMap::from([
                ("app".to_string(), paths(&["lib"])),
                ("lib".to_string(), paths(&["api"])),
            ]),
        );
        assert_eq!(order, ["api", "lib", "app"]);
        assert_eq!(steps_left(1), 1);
        assert_eq!(steps_left(8), 4);
        assert_eq!(steps_left(200), 9);
    }
}
