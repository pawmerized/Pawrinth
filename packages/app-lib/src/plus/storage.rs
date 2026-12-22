//! What Pawrinth's data takes on disk, and clearing what's safe to clear: world backups
//! of instances that were deleted, and game logs and crash reports nobody has looked at
//! in a week.

use super::world_backups;
use crate::State;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Logs and crash reports younger than this are kept, since crash help reads them.
const KEEP_LOGS_FOR: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const LOG_FOLDERS: [&str; 2] = ["logs", "crash-reports"];
/// The game's current log, which the next launch replaces anyway.
const CURRENT_LOG: &str = "latest.log";

#[derive(Clone, Debug, Serialize)]
pub struct InstanceSize {
    pub id: String,
    pub name: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct StorageReport {
    /// Biggest first. Mods shared between instances count in each of them.
    pub instances: Vec<InstanceSize>,
    /// Minecraft versions, libraries and assets.
    pub game_files: u64,
    pub java: u64,
    /// Downloaded mods, packs and other content kept once for every instance.
    pub downloads: u64,
    pub world_backups: u64,
    /// The part of `world_backups` whose instance was deleted.
    pub orphaned_backups: u64,
    /// Logs and crash reports older than a week.
    pub old_logs: u64,
    pub backups_folder: PathBuf,
    /// Whether someone chose the backups folder instead of Pawrinth's data folder.
    pub backups_folder_chosen: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Cleanup {
    OrphanedBackups,
    OldLogs,
}

fn folder_size(path: &Path) -> u64 {
    let mut total = 0;
    let mut pending = vec![path.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if metadata.is_dir() {
                pending.push(entry.path());
            } else if metadata.is_file() {
                total += metadata.len();
            }
        }
    }
    total
}

/// Files in an instance's log folders that are older than a week.
fn old_log_files(instance: &Path, now: SystemTime) -> Vec<(PathBuf, u64)> {
    let mut files = Vec::new();
    for folder in LOG_FOLDERS {
        for entry in fs::read_dir(instance.join(folder))
            .into_iter()
            .flatten()
            .flatten()
        {
            let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            let old = metadata.modified().is_ok_and(|modified| {
                now.duration_since(modified).unwrap_or_default() > KEEP_LOGS_FOR
            });
            if metadata.is_file() && old && entry.file_name() != CURRENT_LOG {
                files.push((entry.path(), metadata.len()));
            }
        }
    }
    files
}

/// Backup folders whose instance no longer exists.
fn orphaned_backup_folders(
    root: &Path,
    instance_folders: &HashSet<String>,
) -> Vec<PathBuf> {
    fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter(|entry| {
            !instance_folders
                .contains(entry.file_name().to_string_lossy().as_ref())
        })
        .map(|entry| entry.path())
        .collect()
}

struct Layout {
    instances: Vec<(String, String, PathBuf)>,
    backups: PathBuf,
    backups_chosen: bool,
}

async fn layout() -> crate::Result<Layout> {
    let mut instances = Vec::new();
    for metadata in crate::api::instance::list().await? {
        let instance = metadata.instance;
        let path = crate::api::instance::get_full_path(&instance.id).await?;
        instances.push((instance.id, instance.name, path));
    }
    Ok(Layout {
        instances,
        backups: world_backups::folder().await?,
        backups_chosen: super::settings::get()
            .await?
            .world_backups
            .folder
            .is_some(),
    })
}

/// Backup folders whose instance was deleted. None in a folder someone chose, since
/// another computer can keep its backups there too, as in a shared OneDrive folder.
fn orphaned_backups(layout: &Layout) -> Vec<PathBuf> {
    if layout.backups_chosen {
        return Vec::new();
    }
    let in_use: HashSet<String> = layout
        .instances
        .iter()
        .map(|(id, _, _)| world_backups::instance_folder(id))
        .collect();
    orphaned_backup_folders(&layout.backups, &in_use)
}

pub async fn report() -> crate::Result<StorageReport> {
    let state = State::get().await?;
    let layout = layout().await?;
    let metadata_dir = state.directories.metadata_dir();
    let java_dir = state.directories.java_versions_dir();
    let store_dir = state.directories.content_store_dir();
    Ok(tokio::task::spawn_blocking(move || {
        let now = SystemTime::now();
        let mut instances: Vec<InstanceSize> = layout
            .instances
            .iter()
            .map(|(id, name, path)| InstanceSize {
                id: id.clone(),
                name: name.clone(),
                bytes: folder_size(path),
            })
            .collect();
        instances.sort_by_key(|item| std::cmp::Reverse(item.bytes));
        let java = folder_size(&java_dir);
        StorageReport {
            instances,
            game_files: folder_size(&metadata_dir).saturating_sub(java),
            java,
            downloads: folder_size(&store_dir),
            world_backups: folder_size(&layout.backups),
            orphaned_backups: orphaned_backups(&layout)
                .iter()
                .map(|folder| folder_size(folder))
                .sum(),
            old_logs: layout
                .instances
                .iter()
                .flat_map(|(_, _, path)| old_log_files(path, now))
                .map(|(_, size)| size)
                .sum(),
            backups_folder: layout.backups,
            backups_folder_chosen: layout.backups_chosen,
        }
    })
    .await?)
}

/// Removes what `cleanup` names and returns how many bytes that freed.
pub async fn clean(cleanup: Cleanup) -> crate::Result<u64> {
    let layout = layout().await?;
    Ok(tokio::task::spawn_blocking(move || {
        let mut freed = 0;
        match cleanup {
            Cleanup::OrphanedBackups => {
                for folder in orphaned_backups(&layout) {
                    let size = folder_size(&folder);
                    match fs::remove_dir_all(&folder) {
                        Ok(()) => freed += size,
                        Err(error) => tracing::warn!(
                            "Couldn't remove old world backups: {error}"
                        ),
                    }
                }
            }
            Cleanup::OldLogs => {
                let now = SystemTime::now();
                for (file, size) in layout
                    .instances
                    .iter()
                    .flat_map(|(_, _, path)| old_log_files(path, now))
                {
                    if fs::remove_file(&file).is_ok() {
                        freed += size;
                    }
                }
            }
        }
        freed
    })
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_week_old_logs_and_never_the_current_one_count() {
        let instance = tempfile::tempdir().unwrap();
        let logs = instance.path().join("logs");
        fs::create_dir_all(&logs).unwrap();
        fs::create_dir_all(instance.path().join("crash-reports")).unwrap();
        for name in ["2026-01-01-1.log.gz", CURRENT_LOG] {
            fs::write(logs.join(name), b"log").unwrap();
        }
        fs::write(
            instance.path().join("crash-reports").join("crash.txt"),
            b"crash",
        )
        .unwrap();

        let soon = SystemTime::now() + Duration::from_secs(60);
        assert!(old_log_files(instance.path(), soon).is_empty());
        let later = SystemTime::now() + KEEP_LOGS_FOR * 2;
        let mut names: Vec<String> = old_log_files(instance.path(), later)
            .into_iter()
            .map(|(path, _)| {
                path.file_name().unwrap().to_string_lossy().to_string()
            })
            .collect();
        names.sort();
        assert_eq!(names, ["2026-01-01-1.log.gz", "crash.txt"]);
    }

    #[test]
    fn backups_of_existing_instances_are_never_orphaned() {
        let root = tempfile::tempdir().unwrap();
        for folder in ["local_kept", "local_gone"] {
            fs::create_dir_all(root.path().join(folder).join("World")).unwrap();
        }
        let in_use = HashSet::from(["local_kept".to_string()]);
        let orphaned = orphaned_backup_folders(root.path(), &in_use);
        assert_eq!(orphaned, [root.path().join("local_gone")]);

        let shared = Layout {
            instances: Vec::new(),
            backups: root.path().to_path_buf(),
            backups_chosen: true,
        };
        assert!(orphaned_backups(&shared).is_empty());
    }
}
