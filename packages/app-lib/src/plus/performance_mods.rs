//! Well-known performance mods for an instance in one go. Each job has one or two mods
//! that do it; the first with a version for the instance's Minecraft version and loader
//! goes in, with its dependencies. A job is left alone when the instance already has a
//! mod that does it, including ones that clash with these, such as OptiFine.

use super::installed_identity::{self, name_key};
use super::mod_library::{
    LibraryMod, MODRINTH, SkipReason, already_installed, install_modrinth,
};
use crate::State;
use crate::state::ModLoader;
use crate::{ErrorKind, event};
use anyhow::bail;
use serde::Serialize;

/// A Modrinth project: its id, slug and name.
type Candidate = (&'static str, &'static str, &'static str);

struct Job {
    id: &'static str,
    /// Tried in order.
    candidates: &'static [Candidate],
    /// Other mods that already do this job or clash with the candidates, by name.
    same_job: &'static [&'static str],
}

const JOBS: &[Job] = &[
    Job {
        id: "rendering",
        candidates: &[
            ("AANobbMI", "sodium", "Sodium"),
            ("sk9rgfiA", "embeddium", "Embeddium"),
        ],
        same_job: &["Rubidium", "Magnesium", "OptiFine", "OptiFabric"],
    },
    Job {
        id: "game_logic",
        candidates: &[
            ("gvQqBUqZ", "lithium", "Lithium"),
            ("qa2H4BS9", "canary", "Canary"),
        ],
        same_job: &["Radium"],
    },
    Job {
        id: "memory",
        candidates: &[("uXXizFIs", "ferrite-core", "FerriteCore")],
        same_job: &[],
    },
    Job {
        id: "loading",
        candidates: &[("nmDcB62a", "modernfix", "ModernFix")],
        same_job: &[],
    },
    Job {
        id: "entities",
        candidates: &[("NNAgCjsB", "entityculling", "Entity Culling")],
        same_job: &[],
    },
    Job {
        id: "drawing",
        candidates: &[("5ZwdcRci", "immediatelyfast", "ImmediatelyFast")],
        same_job: &[],
    },
];

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Outcome {
    Added {
        name: String,
    },
    /// The instance already has a mod that does this.
    AlreadyHas {
        name: String,
    },
    /// None of the mods has a version for the instance.
    NoVersion,
    Failed {
        detail: Option<String>,
    },
}

#[derive(Clone, Debug, Serialize)]
pub struct JobResult {
    pub job: &'static str,
    pub outcome: Outcome,
}

fn library_mod((project_id, slug, name): Candidate) -> LibraryMod {
    LibraryMod {
        source: MODRINTH.to_string(),
        project_id: project_id.to_string(),
        name: name.to_string(),
        slug: Some(slug.to_string()),
        icon_url: None,
        auto_install: true,
    }
}

/// The mod already doing `job`, by the names an instance's files give.
fn doing_job(job: &Job, names: &[String]) -> Option<&'static str> {
    job.candidates
        .iter()
        .map(|(_, _, name)| *name)
        .chain(job.same_job.iter().copied())
        .find(|name| names.binary_search(&name_key(name)).is_ok())
}

async fn add_job(instance_id: &str, job: &Job, state: &State) -> Outcome {
    let identity =
        match installed_identity::of_instance(instance_id, state).await {
            Ok(identity) => identity,
            Err(error) => {
                return Outcome::Failed {
                    detail: Some(error.to_string()),
                };
            }
        };
    if let Some(name) = doing_job(job, &identity.names) {
        return Outcome::AlreadyHas {
            name: name.to_string(),
        };
    }
    for candidate in job.candidates {
        let item = library_mod(*candidate);
        match already_installed(instance_id, &item, state).await {
            Ok(true) => return Outcome::AlreadyHas { name: item.name },
            Ok(false) => {}
            Err(error) => {
                return Outcome::Failed {
                    detail: Some(error.to_string()),
                };
            }
        }
        match install_modrinth(instance_id, &item, state).await {
            Ok(()) => return Outcome::Added { name: item.name },
            Err((SkipReason::NoMatchingVersion, _)) => continue,
            Err((_, detail)) => return Outcome::Failed { detail },
        }
    }
    Outcome::NoVersion
}

/// Adds a mod for each job the instance doesn't have covered yet.
pub async fn add(instance_id: &str) -> crate::Result<Vec<JobResult>> {
    let state = State::get().await?;
    let Some(metadata) = crate::api::instance::get(instance_id).await? else {
        bail!(ErrorKind::InputError("unknown instance".to_string()));
    };
    if metadata.applied_content_set.loader == ModLoader::Vanilla {
        bail!(ErrorKind::InputError(
            "this instance has no mod loader, so it can't use mods".to_string()
        ));
    }
    let mut results = Vec::with_capacity(JOBS.len());
    for job in JOBS {
        results.push(JobResult {
            job: job.id,
            outcome: add_job(instance_id, job, &state).await,
        });
    }
    if results
        .iter()
        .any(|result| matches!(result.outcome, Outcome::Added { .. }))
    {
        let _ = event::emit::emit_instance(
            instance_id,
            event::InstancePayloadType::Edited,
        )
        .await;
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mod_that_does_the_job_or_clashes_covers_it() {
        let mut names: Vec<String> =
            ["optifine", "fabricapi"].map(String::from).to_vec();
        names.sort();
        assert_eq!(doing_job(&JOBS[0], &names), Some("OptiFine"));
        assert_eq!(doing_job(&JOBS[1], &names), None);
        let names = vec![name_key("Entity Culling")];
        assert_eq!(doing_job(&JOBS[4], &names), Some("Entity Culling"));
    }
}
