//! Importing a `.zip`: a CurseForge modpack, an instance exported from Prism Launcher or
//! MultiMC, or a Modrinth modpack with the wrong extension. Each one goes to the installer
//! that already handles it, so this only recognizes and unpacks them.

use super::curseforge_pack::display_name;
use crate::ErrorKind;
use crate::event::LoadingBarType;
use crate::event::emit::{emit_loading, init_loading};
use crate::install::InstallJobSnapshot;
use crate::pack::import::ImportLauncherType;
use crate::state::State;
use anyhow::bail;
use path_util::SafeRelativeUtf8UnixPathBuf;
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

const IMPORTS_FOLDER: &str = "zip-imports";
/// Where the Prism and MultiMC importer looks when there's no launcher configuration.
const INSTANCES_FOLDER: &str = "instances";
const ICONS_FOLDER: &str = "icons";
/// Unpacked instances are removed once they're imported. One whose import failed or was
/// cancelled stays this long, so it can be retried.
const KEEP_UNPACKED: Duration = Duration::from_secs(24 * 60 * 60);
const SPARE_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ZipKind {
    ModrinthPack,
    CurseforgePack,
    Instance,
}

#[derive(Clone, Debug, Serialize)]
pub struct ZipContents {
    pub kind: ZipKind,
    /// Mods inside the file itself, which no site has checked.
    pub bundled_mods: Vec<String>,
}

/// What the file is, and the folder inside it that has the instance.
fn identify(names: &[String]) -> Option<(ZipKind, String)> {
    let has = |wanted: &str| names.iter().any(|name| name == wanted);
    if has("modrinth.index.json") {
        return Some((ZipKind::ModrinthPack, String::new()));
    }
    let instance = names.iter().find_map(|name| {
        let prefix = name.strip_suffix("mmc-pack.json")?;
        let shallow = prefix.is_empty()
            || (prefix.ends_with('/') && prefix.matches('/').count() == 1);
        (shallow && has(&format!("{prefix}instance.cfg")))
            .then(|| prefix.to_string())
    });
    if let Some(prefix) = instance {
        return Some((ZipKind::Instance, prefix));
    }
    has("manifest.json").then(|| (ZipKind::CurseforgePack, String::new()))
}

type Archive = zip::ZipArchive<std::io::BufReader<std::fs::File>>;

fn open(path: &Path) -> crate::Result<(Archive, ZipKind, String)> {
    let mut archive = zip::ZipArchive::new(std::io::BufReader::new(
        std::fs::File::open(path)?,
    ))
    .map_err(|_| {
        ErrorKind::InputError("this .zip file can't be read".to_string())
    })?;
    let names = entry_names(&mut archive)?;
    let Some((kind, prefix)) = identify(&names) else {
        bail!(ErrorKind::InputError(
            "this .zip isn't a CurseForge or Modrinth modpack, or an instance exported from Prism Launcher or MultiMC"
                .to_string()
        ));
    };
    Ok((archive, kind, prefix))
}

fn entry_names(archive: &mut Archive) -> crate::Result<Vec<String>> {
    (0..archive.len())
        .map(|index| {
            Ok(archive.by_index_raw(index)?.name()?.replace('\\', "/"))
        })
        .collect()
}

pub async fn inspect(path: PathBuf) -> crate::Result<ZipContents> {
    tokio::task::spawn_blocking(move || {
        let (mut archive, kind, _) = open(&path)?;
        let bundled_mods = entry_names(&mut archive)?
            .into_iter()
            .filter(|name| {
                name.ends_with(".jar") || name.ends_with(".jar.disabled")
            })
            .map(|name| name.rsplit('/').next().unwrap_or_default().to_string())
            .collect();
        Ok(ZipContents { kind, bundled_mods })
    })
    .await?
}

/// Unpacks an instance into `destination`, reporting each file's size once it's written.
/// Links and paths that lead out of the folder are never followed.
fn unpack(
    archive: &mut Archive,
    prefix: &str,
    destination: &Path,
    progress: impl Fn(u64),
) -> crate::Result<()> {
    let mut seen = HashSet::new();
    for index in 0..archive.len() {
        let entry = archive.by_index(index)?;
        let name = entry.name()?.replace('\\', "/");
        let Some(relative) = name.strip_prefix(prefix) else {
            continue;
        };
        if entry.is_dir() || relative.is_empty() || relative.ends_with('/') {
            continue;
        }
        if entry.is_symlink() {
            tracing::warn!("Skipping a link in an imported .zip: {relative}");
            continue;
        }
        if SafeRelativeUtf8UnixPathBuf::try_from(relative.to_string()).is_err()
        {
            bail!(ErrorKind::InputError(format!(
                "this .zip contains an unsafe file path: {relative}"
            )));
        }
        if !seen.insert(relative.to_lowercase()) {
            continue;
        }
        let target = destination.join(relative);
        if let Some(folder) = target.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let size = entry.size();
        let mut file = std::fs::File::create(&target)?;
        // One byte more than it claims, so an entry that hides its real size is caught.
        let written = std::io::copy(&mut entry.take(size + 1), &mut file)?;
        if written != size {
            bail!(ErrorKind::InputError(format!(
                "{relative} in this .zip is damaged"
            )));
        }
        progress(size);
    }
    Ok(())
}

/// Prism puts the instance's icon next to its files, and the importer looks in `icons`.
fn collect_icons(instance: &Path, icons: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(icons)?;
    for entry in std::fs::read_dir(instance)? {
        let path = entry?.path();
        let is_image = path.extension().is_some_and(|extension| {
            ["png", "jpg", "jpeg", "gif", "webp"]
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        });
        if let (true, Some(name)) = (is_image, path.file_name()) {
            std::fs::copy(&path, icons.join(name))?;
        }
    }
    Ok(())
}

fn imports_dir(state: &State) -> PathBuf {
    state.directories.caches_dir().join(IMPORTS_FOLDER)
}

async fn remove_old(state: &State) {
    let Ok(mut entries) = tokio::fs::read_dir(imports_dir(state)).await else {
        return;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let old = entry
            .metadata()
            .await
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > KEEP_UNPACKED);
        if old {
            let _ = tokio::fs::remove_dir_all(entry.path()).await;
        }
    }
}

/// Runs after every launcher import, and only removes folders unpacked from a `.zip`.
pub(crate) async fn finish_import(base_path: &Path, state: &State) {
    if base_path.parent() != Some(imports_dir(state).as_path()) {
        return;
    }
    if let Err(error) = tokio::fs::remove_dir_all(base_path).await {
        tracing::warn!("Couldn't remove an unpacked .zip: {error}");
    }
}

/// Unpacks an instance exported from Prism Launcher or MultiMC and starts importing it.
pub async fn import_instance(
    path: PathBuf,
) -> crate::Result<InstallJobSnapshot> {
    let state = State::get().await?;
    remove_old(&state).await;
    let name =
        display_name(&path.file_stem().unwrap_or_default().to_string_lossy());
    let base = imports_dir(&state).join(uuid::Uuid::new_v4().to_string());
    crate::util::io::create_dir_all(&base).await?;

    let bar = init_loading(
        LoadingBarType::PackImport {
            pack_name: name.clone(),
        },
        1.0,
        "Unpacking the .zip",
    )
    .await
    .ok();
    let (instance, folder) =
        (base.join(INSTANCES_FOLDER).join(&name), base.clone());
    let unpacked = tokio::task::spawn_blocking(move || -> crate::Result<()> {
        let (mut archive, kind, prefix) = open(&path)?;
        if kind != ZipKind::Instance {
            bail!(ErrorKind::InputError(
                "this .zip isn't an exported instance".to_string()
            ));
        }
        let mut total = 0_u64;
        for index in 0..archive.len() {
            total = total.saturating_add(archive.by_index_raw(index)?.size());
        }
        if fs4::available_space(&folder)? < total.saturating_add(SPARE_BYTES) {
            bail!(ErrorKind::InputError(
                "there isn't enough free space to unpack this .zip".to_string()
            ));
        }
        unpack(&mut archive, &prefix, &instance, |bytes| {
            if let Some(bar) = &bar {
                let _ =
                    emit_loading(bar, bytes as f64 / total.max(1) as f64, None);
            }
        })?;
        collect_icons(&instance, &folder.join(ICONS_FOLDER))?;
        Ok(())
    })
    .await?;
    if let Err(error) = unpacked {
        let _ = tokio::fs::remove_dir_all(&base).await;
        return Err(error);
    }
    crate::install::import_instance(
        ImportLauncherType::PrismLauncher,
        base,
        name,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_string()).collect()
    }

    fn archive(dir: &Path, files: &[(&str, &str)]) -> PathBuf {
        let path = dir.join("test.zip");
        let mut writer =
            zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        for (name, text) in files {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(text.as_bytes()).unwrap();
        }
        writer.finish().unwrap();
        path
    }

    #[test]
    fn recognizes_each_kind() {
        let kind = |list: &[&str]| identify(&names(list));
        assert_eq!(
            kind(&["modrinth.index.json", "overrides/mods/a.jar"]),
            Some((ZipKind::ModrinthPack, String::new()))
        );
        assert_eq!(
            kind(&["manifest.json", "modlist.html"]),
            Some((ZipKind::CurseforgePack, String::new()))
        );
        assert_eq!(
            kind(&["instance.cfg", "mmc-pack.json", ".minecraft/options.txt"]),
            Some((ZipKind::Instance, String::new()))
        );
        assert_eq!(
            kind(&["My Pack/instance.cfg", "My Pack/mmc-pack.json"]),
            Some((ZipKind::Instance, "My Pack/".to_string()))
        );
        // A world, a resource pack and an instance buried deeper aren't guessed at.
        assert_eq!(kind(&["world/level.dat"]), None);
        assert_eq!(kind(&["pack.mcmeta", "assets/a.png"]), None);
        assert_eq!(kind(&["a/b/instance.cfg", "a/b/mmc-pack.json"]), None);
        assert_eq!(kind(&["my-mmc-pack.json", "instance.cfg"]), None);
    }

    #[test]
    fn unpacks_only_the_instance_folder() {
        let dir = tempfile::tempdir().unwrap();
        let path = archive(
            dir.path(),
            &[
                ("Pack/instance.cfg", "name=Pack"),
                ("Pack/mmc-pack.json", "{}"),
                ("Pack/.minecraft/config/a.txt", "hello"),
                ("readme.txt", "outside"),
            ],
        );
        let (mut zip, kind, prefix) = open(&path).unwrap();
        assert_eq!(kind, ZipKind::Instance);
        let target = dir.path().join("out");
        unpack(&mut zip, &prefix, &target, |_| {}).unwrap();
        assert_eq!(
            std::fs::read_to_string(target.join(".minecraft/config/a.txt"))
                .unwrap(),
            "hello"
        );
        assert!(!target.join("readme.txt").exists());
    }

    #[test]
    fn refuses_paths_that_leave_the_folder() {
        for unsafe_name in ["../escaped.txt", "/escaped.txt", "C:/escaped.txt"]
        {
            let dir = tempfile::tempdir().unwrap();
            let path = archive(
                dir.path(),
                &[
                    ("instance.cfg", ""),
                    ("mmc-pack.json", "{}"),
                    (unsafe_name, "no"),
                ],
            );
            let (mut zip, _, prefix) = open(&path).unwrap();
            let target = dir.path().join("a").join("b");
            assert!(
                unpack(&mut zip, &prefix, &target, |_| {}).is_err(),
                "{unsafe_name} was accepted"
            );
            assert!(!dir.path().join("a").join("escaped.txt").exists());
        }
    }
}
