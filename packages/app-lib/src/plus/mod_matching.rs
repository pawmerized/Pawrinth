//! Recognises mods that weren't installed through Pawrinth: jars from Technic, the FTB
//! App, another launcher or a folder someone copied in.
//!
//! - **Modrinth.** A jar whose exact bytes are on Modrinth is already recognised by its
//!   SHA-1 when content is listed, so it's never linked to CurseForge as well.
//! - **CurseForge.** Other jars are looked up by CurseForge's fingerprint. An exact match
//!   whose loader agrees with the jar's own metadata is linked to that CurseForge file,
//!   and CurseForge updates manage it from then on.
//! - **Duplicates** are found by the mod ids declared inside each jar and by project,
//!   never by file name.
//! - **The same mod on Modrinth.** A CurseForge file can be switched to Modrinth only
//!   when Modrinth has the same version for this Minecraft version and loader, the two
//!   projects link the same source code, and the Modrinth jar declares the same mod.
//!
//! Nothing is removed or replaced without someone choosing to, and a snapshot is taken
//! first so it can be undone from the instance's history.

use super::curseforge::{self as cf, DataMode};
use super::operations;
use crate::ErrorKind;
use crate::state::content_store::content_file_path;
use crate::state::instances::adapters::sqlite::{content_rows, instance_rows};
use crate::state::{CachedEntry, InstanceFile, ModLoader, State};
use anyhow::bail;
use serde::Serialize;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

/// Nested jars are only read this deep.
const MAX_NESTING: u8 = 1;
/// A metadata file larger than this isn't one.
const MAX_METADATA_BYTES: u64 = 4 * 1024 * 1024;
/// Ids every loader provides itself. Fabric Loader and NeoForge also ship MixinExtras.
const BUILT_IN_IDS: [&str; 11] = [
    "minecraft",
    "java",
    "fabricloader",
    "fabric-loader",
    "quilt_loader",
    "quilt_base",
    "forge",
    "neoforge",
    "fml",
    "javafml",
    "mixinextras",
];
/// Missing mods looked up on Modrinth at once, so a broken instance can't send dozens
/// of searches.
const MAX_LOOKUPS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JarLoader {
    Fabric,
    Quilt,
    Forge,
    NeoForge,
}

/// What a mod jar says about itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct JarMetadata {
    pub loaders: Vec<JarLoader>,
    /// The mods the jar declares, its own first.
    pub mod_ids: Vec<String>,
    /// Mods bundled inside it, and ids it provides for others.
    pub bundled_ids: Vec<String>,
    pub name: Option<String>,
    pub version: Option<String>,
    /// Minecraft versions it supports, as written. Several mean any of them.
    pub minecraft: Vec<String>,
    /// How `minecraft` is written.
    pub minecraft_style: Option<RangeStyle>,
    /// Mods it requires, other than Minecraft and its loader, with the loader whose
    /// metadata says so. A jar for several loaders can need different mods on each.
    pub requires: Vec<(JarLoader, String)>,
}

impl JarMetadata {
    /// The mods this jar needs when `loader` loads it.
    pub fn requirements(&self, loader: ModLoader) -> Vec<&str> {
        let has = |kind| self.loaders.contains(&kind);
        let read = match loader {
            ModLoader::Quilt if has(JarLoader::Quilt) => JarLoader::Quilt,
            ModLoader::Fabric | ModLoader::Quilt => JarLoader::Fabric,
            ModLoader::NeoForge if has(JarLoader::NeoForge) => {
                JarLoader::NeoForge
            }
            ModLoader::Forge | ModLoader::NeoForge => JarLoader::Forge,
            _ => return Vec::new(),
        };
        self.requires
            .iter()
            .filter(|(kind, _)| *kind == read)
            .map(|(_, id)| id.as_str())
            .collect()
    }

    fn require(&mut self, loader: JarLoader, id: &str) {
        let id = id.trim().to_ascii_lowercase();
        if !id.is_empty()
            && !self
                .requires
                .iter()
                .any(|(kind, known)| *kind == loader && *known == id)
        {
            self.requires.push((loader, id));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RangeStyle {
    /// Fabric and Quilt predicates such as `>=1.20 <1.21`, `~1.20.1` or `1.20.x`.
    Semver,
    /// Maven ranges such as `[1.20.1,1.21)`, used by Forge and NeoForge.
    Maven,
    /// One exact version such as `1.12.2`, as old `mcmod.info` files give it.
    Exact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Compatibility {
    Compatible,
    Incompatible,
    Unknown,
}

fn push_unique(list: &mut Vec<String>, value: &str) {
    let value = value.trim().to_ascii_lowercase();
    if !value.is_empty() && !list.contains(&value) {
        list.push(value);
    }
}

fn read_entry_text<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    name: &str,
) -> Option<String> {
    let entry = archive.by_name(name).ok()?;
    if entry.size() > MAX_METADATA_BYTES {
        return None;
    }
    let mut text = String::new();
    entry
        .take(MAX_METADATA_BYTES)
        .read_to_string(&mut text)
        .ok()?;
    Some(text.trim_start_matches('\u{feff}').to_string())
}

fn read_entry_bytes<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    name: &str,
    limit: u64,
) -> Option<Vec<u8>> {
    let entry = archive.by_name(name).ok()?;
    if entry.size() > limit {
        return None;
    }
    let mut bytes = Vec::with_capacity(entry.size() as usize);
    entry.take(limit).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

fn json_strings(value: &serde_json::Value) -> Vec<String> {
    match value {
        serde_json::Value::String(text) => vec![text.clone()],
        serde_json::Value::Array(items) => items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

fn is_built_in(id: &str) -> bool {
    BUILT_IN_IDS.contains(&id)
}

fn nested_ids<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    paths: &[String],
    depth: u8,
) -> Vec<String> {
    if depth >= MAX_NESTING {
        return Vec::new();
    }
    let mut ids = Vec::new();
    for path in paths {
        let Some(bytes) = read_entry_bytes(archive, path, 64 * 1024 * 1024)
        else {
            continue;
        };
        let Ok(mut nested) = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        else {
            continue;
        };
        let metadata = metadata_from_archive(&mut nested, depth + 1);
        for id in metadata.mod_ids.iter().chain(&metadata.bundled_ids) {
            push_unique(&mut ids, id);
        }
    }
    ids
}

fn read_fabric<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    metadata: &mut JarMetadata,
    depth: u8,
) {
    let Some(value) = read_entry_text(archive, "fabric.mod.json")
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
    else {
        return;
    };
    let Some(id) = value.get("id").and_then(serde_json::Value::as_str) else {
        return;
    };
    metadata.loaders.push(JarLoader::Fabric);
    push_unique(&mut metadata.mod_ids, id);
    for provided in value.get("provides").map(json_strings).unwrap_or_default()
    {
        push_unique(&mut metadata.bundled_ids, &provided);
    }
    metadata.name = metadata.name.take().or_else(|| {
        value
            .get("name")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    });
    metadata.version = metadata.version.take().or_else(|| {
        value
            .get("version")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    });
    if let Some(depends) =
        value.get("depends").and_then(serde_json::Value::as_object)
    {
        for (dependency, versions) in depends {
            let dependency = dependency.to_ascii_lowercase();
            if dependency == "minecraft" {
                metadata.minecraft = json_strings(versions);
                metadata.minecraft_style = Some(RangeStyle::Semver);
            } else if !is_built_in(&dependency) {
                metadata.require(JarLoader::Fabric, &dependency);
            }
        }
    }
    let jars: Vec<String> = value
        .get("jars")
        .and_then(serde_json::Value::as_array)
        .map(|jars| {
            jars.iter()
                .filter_map(|jar| {
                    jar.get("file")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default();
    for id in nested_ids(archive, &jars, depth) {
        push_unique(&mut metadata.bundled_ids, &id);
    }
}

fn read_quilt<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    metadata: &mut JarMetadata,
    depth: u8,
) {
    let Some(loader) = read_entry_text(archive, "quilt.mod.json")
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| value.get("quilt_loader").cloned())
    else {
        return;
    };
    let Some(id) = loader.get("id").and_then(serde_json::Value::as_str) else {
        return;
    };
    metadata.loaders.push(JarLoader::Quilt);
    push_unique(&mut metadata.mod_ids, id);
    metadata.name = metadata.name.take().or_else(|| {
        loader
            .pointer("/metadata/name")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    });
    metadata.version = metadata.version.take().or_else(|| {
        loader
            .get("version")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    });
    for dependency in loader
        .get("depends")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
    {
        let (id, versions) = match dependency {
            serde_json::Value::String(id) => (id.clone(), Vec::new()),
            serde_json::Value::Object(object)
                if object
                    .get("optional")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false) =>
            {
                continue;
            }
            serde_json::Value::Object(object) => (
                object
                    .get("id")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                object.get("versions").map(json_strings).unwrap_or_default(),
            ),
            _ => continue,
        };
        let id = id.to_ascii_lowercase();
        if id == "minecraft" {
            metadata.minecraft = versions;
            metadata.minecraft_style = Some(RangeStyle::Semver);
        } else if !is_built_in(&id) {
            metadata.require(JarLoader::Quilt, &id);
        }
    }
    let jars: Vec<String> =
        loader.get("jars").map(json_strings).unwrap_or_default();
    for id in nested_ids(archive, &jars, depth) {
        push_unique(&mut metadata.bundled_ids, &id);
    }
}

fn manifest_version<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
) -> Option<String> {
    read_entry_text(archive, "META-INF/MANIFEST.MF")?
        .lines()
        .find_map(|line| {
            line.strip_prefix("Implementation-Version:")
                .map(|version| version.trim().to_string())
        })
        .filter(|version| !version.is_empty())
}

fn read_mods_toml<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    file: &str,
    loader: JarLoader,
    metadata: &mut JarMetadata,
    depth: u8,
) {
    let Some(value) = read_entry_text(archive, file)
        .and_then(|text| text.parse::<toml::Table>().ok())
    else {
        return;
    };
    let mods = value
        .get("mods")
        .and_then(toml::Value::as_array)
        .cloned()
        .unwrap_or_default();
    let ids: Vec<String> = mods
        .iter()
        .filter_map(|entry| {
            entry
                .get("modId")
                .and_then(toml::Value::as_str)
                .map(str::to_string)
        })
        .collect();
    if ids.is_empty() {
        return;
    }
    if !metadata.loaders.contains(&loader) {
        metadata.loaders.push(loader);
    }
    for id in &ids {
        push_unique(&mut metadata.mod_ids, id);
    }
    let first = &mods[0];
    metadata.name = metadata.name.take().or_else(|| {
        first
            .get("displayName")
            .and_then(toml::Value::as_str)
            .map(str::to_string)
    });
    if metadata.version.is_none() {
        let version = first
            .get("version")
            .and_then(toml::Value::as_str)
            .map(str::to_string);
        metadata.version = match version {
            Some(version) if version.contains("${") => {
                manifest_version(archive)
            }
            other => other,
        };
    }
    if let Some(dependencies) =
        value.get("dependencies").and_then(toml::Value::as_table)
    {
        for entries in dependencies.values() {
            for dependency in entries.as_array().into_iter().flatten() {
                let Some(id) = dependency
                    .get("modId")
                    .and_then(toml::Value::as_str)
                    .map(str::to_ascii_lowercase)
                else {
                    continue;
                };
                let mandatory =
                    dependency.get("mandatory").and_then(toml::Value::as_bool);
                let kind = dependency.get("type").and_then(toml::Value::as_str);
                // NeoForge counts a dependency that names no type as required.
                let required = mandatory == Some(true)
                    || kind.is_some_and(|kind| {
                        kind.eq_ignore_ascii_case("required")
                    })
                    || (mandatory.is_none()
                        && kind.is_none()
                        && loader == JarLoader::NeoForge);
                let server_only = dependency
                    .get("side")
                    .and_then(toml::Value::as_str)
                    .is_some_and(|side| side.eq_ignore_ascii_case("server"));
                if id == "minecraft" {
                    if let Some(range) = dependency
                        .get("versionRange")
                        .and_then(toml::Value::as_str)
                        && metadata.minecraft.is_empty()
                    {
                        metadata.minecraft = vec![range.to_string()];
                        metadata.minecraft_style = Some(RangeStyle::Maven);
                    }
                } else if required
                    && !server_only
                    && !is_built_in(&id)
                    && !ids.iter().any(|own| own.eq_ignore_ascii_case(&id))
                {
                    metadata.require(loader, &id);
                }
            }
        }
    }
    let jars = jarjar_paths(archive);
    for id in nested_ids(archive, &jars, depth) {
        push_unique(&mut metadata.bundled_ids, &id);
    }
}

/// The jars Forge and NeoForge load from inside this one.
fn jarjar_paths<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
) -> Vec<String> {
    read_entry_text(archive, "META-INF/jarjar/metadata.json")
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|value| value.get("jars").cloned())
        .and_then(|jars| jars.as_array().cloned())
        .map(|jars| {
            jars.iter()
                .filter_map(|jar| {
                    jar.get("path")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A jar with no metadata of its own that only carries mods for Forge or NeoForge to
/// load, such as Kotlin for Forge or Sinytra Connector, counts as the mods it carries.
fn read_carried<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    metadata: &mut JarMetadata,
    depth: u8,
) {
    if depth >= MAX_NESTING {
        return;
    }
    for path in jarjar_paths(archive) {
        let Some(bytes) = read_entry_bytes(archive, &path, 64 * 1024 * 1024)
        else {
            continue;
        };
        let Ok(mut nested) = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        else {
            continue;
        };
        let carried = metadata_from_archive(&mut nested, depth + 1);
        for loader in carried.loaders {
            if !metadata.loaders.contains(&loader) {
                metadata.loaders.push(loader);
            }
        }
        for id in &carried.mod_ids {
            push_unique(&mut metadata.mod_ids, id);
        }
        for id in &carried.bundled_ids {
            push_unique(&mut metadata.bundled_ids, id);
        }
        metadata.name = metadata.name.take().or(carried.name);
        metadata.version = metadata.version.take().or(carried.version);
    }
}

fn read_mcmod_info<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    metadata: &mut JarMetadata,
) {
    let Some(value) = read_entry_text(archive, "mcmod.info")
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
    else {
        return;
    };
    let mods = match &value {
        serde_json::Value::Array(mods) => mods.clone(),
        serde_json::Value::Object(object) => object
            .get("modList")
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    let mut found = false;
    for entry in &mods {
        let Some(id) = entry.get("modid").and_then(serde_json::Value::as_str)
        else {
            continue;
        };
        found = true;
        push_unique(&mut metadata.mod_ids, id);
        if metadata.name.is_none() {
            metadata.name = entry
                .get("name")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string);
        }
        if metadata.version.is_none() {
            metadata.version = entry
                .get("version")
                .and_then(serde_json::Value::as_str)
                .filter(|version| !version.contains("${"))
                .map(str::to_string);
        }
        if metadata.minecraft.is_empty()
            && let Some(minecraft) =
                entry.get("mcversion").and_then(serde_json::Value::as_str)
        {
            metadata.minecraft = vec![minecraft.to_string()];
            metadata.minecraft_style = Some(RangeStyle::Exact);
        }
    }
    if found && !metadata.loaders.contains(&JarLoader::Forge) {
        metadata.loaders.push(JarLoader::Forge);
    }
}

fn metadata_from_archive<R: Read + Seek>(
    archive: &mut zip::ZipArchive<R>,
    depth: u8,
) -> JarMetadata {
    let mut metadata = JarMetadata::default();
    read_fabric(archive, &mut metadata, depth);
    read_quilt(archive, &mut metadata, depth);
    read_mods_toml(
        archive,
        "META-INF/neoforge.mods.toml",
        JarLoader::NeoForge,
        &mut metadata,
        depth,
    );
    read_mods_toml(
        archive,
        "META-INF/mods.toml",
        JarLoader::Forge,
        &mut metadata,
        depth,
    );
    if metadata.mod_ids.is_empty() {
        read_mcmod_info(archive, &mut metadata);
    }
    if metadata.mod_ids.is_empty() {
        read_carried(archive, &mut metadata, depth);
    }
    metadata
}

/// Reads a jar's own metadata. `None` for anything that isn't a mod jar.
pub fn read_metadata(path: &Path) -> Option<JarMetadata> {
    let file = std::fs::File::open(path).ok()?;
    let mut archive =
        zip::ZipArchive::new(std::io::BufReader::new(file)).ok()?;
    let metadata = metadata_from_archive(&mut archive, 0);
    (!metadata.mod_ids.is_empty()).then_some(metadata)
}

fn version_parts(version: &str) -> Option<Vec<u64>> {
    let version = version.trim();
    if version.is_empty() {
        return None;
    }
    version
        .split('.')
        .map(|part| part.parse::<u64>().ok())
        .collect()
}

fn compare_parts(a: &[u64], b: &[u64]) -> Ordering {
    let length = a.len().max(b.len());
    for index in 0..length {
        let left = a.get(index).copied().unwrap_or(0);
        let right = b.get(index).copied().unwrap_or(0);
        match left.cmp(&right) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    Ordering::Equal
}

/// One Fabric or Quilt comparator such as `>=1.20`, `~1.20.1`, `1.20.x` or `1.20.1`.
fn semver_term(term: &str, game: &[u64]) -> Option<bool> {
    let term = term.trim().trim_end_matches('-');
    if term.is_empty() || term == "*" {
        return Some(true);
    }
    let (operator, rest) = [">=", "<=", ">", "<", "=", "~", "^"]
        .iter()
        .find_map(|operator| {
            term.strip_prefix(operator).map(|rest| (*operator, rest))
        })
        .unwrap_or(("", term));
    let rest = rest.trim();
    if rest
        .split('.')
        .any(|part| part == "x" || part == "X" || part == "*")
    {
        let prefix: Option<Vec<u64>> = rest
            .split('.')
            .take_while(|part| !matches!(*part, "x" | "X" | "*"))
            .map(|part| part.parse().ok())
            .collect();
        let prefix = prefix?;
        return Some(
            matches!(operator, "" | "=")
                && game.len() >= prefix.len()
                && game[..prefix.len()] == prefix[..],
        );
    }
    let version = version_parts(rest)?;
    let order = compare_parts(game, &version);
    Some(match operator {
        ">=" => order != Ordering::Less,
        ">" => order == Ordering::Greater,
        "<=" => order != Ordering::Greater,
        "<" => order == Ordering::Less,
        "~" => {
            let mut upper = vec![
                version.first().copied().unwrap_or(0),
                version.get(1).copied().unwrap_or(0) + 1,
            ];
            if version.len() < 2 {
                upper = vec![version.first().copied().unwrap_or(0) + 1];
            }
            order != Ordering::Less
                && compare_parts(game, &upper) == Ordering::Less
        }
        "^" => {
            let upper = vec![version.first().copied().unwrap_or(0) + 1];
            order != Ordering::Less
                && compare_parts(game, &upper) == Ordering::Less
        }
        _ => order == Ordering::Equal,
    })
}

fn semver_matches(predicate: &str, game: &[u64]) -> Option<bool> {
    for term in predicate.split_whitespace() {
        if !semver_term(term, game)? {
            return Some(false);
        }
    }
    Some(true)
}

/// Maven ranges such as `[1.20.1,1.21)`, `[1.12.2]` or `[1.19,1.20),[1.20.1,)`. A bare
/// version is a soft requirement, which any version satisfies.
fn maven_matches(spec: &str, game: &[u64]) -> Option<bool> {
    let spec = spec.trim();
    if spec.is_empty() || spec == "*" {
        return Some(true);
    }
    if spec.contains("${") {
        return None;
    }
    if !spec.starts_with('[') && !spec.starts_with('(') {
        return version_parts(spec).map(|_| true);
    }
    let mut ranges = Vec::new();
    let mut start = None;
    for (index, character) in spec.char_indices() {
        match character {
            '[' | '(' => start = Some(index),
            ']' | ')' => {
                if let Some(begin) = start.take() {
                    ranges.push(&spec[begin..=index]);
                }
            }
            _ => {}
        }
    }
    if ranges.is_empty() {
        return None;
    }
    let mut any = false;
    for range in ranges {
        let inclusive_low = range.starts_with('[');
        let inclusive_high = range.ends_with(']');
        let inner = &range[1..range.len() - 1];
        let matched = match inner.split_once(',') {
            None => {
                compare_parts(game, &version_parts(inner)?) == Ordering::Equal
            }
            Some((low, high)) => {
                let low_ok = if low.trim().is_empty() {
                    true
                } else {
                    let order = compare_parts(game, &version_parts(low)?);
                    order == Ordering::Greater
                        || (inclusive_low && order == Ordering::Equal)
                };
                let high_ok = if high.trim().is_empty() {
                    true
                } else {
                    let order = compare_parts(game, &version_parts(high)?);
                    order == Ordering::Less
                        || (inclusive_high && order == Ordering::Equal)
                };
                low_ok && high_ok
            }
        };
        any |= matched;
    }
    Some(any)
}

/// An exact version, or a Maven range when it's written as one.
fn exact_matches(spec: &str, game: &[u64]) -> Option<bool> {
    let spec = spec.trim();
    if spec.starts_with('[') || spec.starts_with('(') {
        return maven_matches(spec, game);
    }
    if spec.contains("${") {
        return None;
    }
    Some(compare_parts(game, &version_parts(spec)?) == Ordering::Equal)
}

pub fn minecraft_compatibility(
    jar: &JarMetadata,
    game_version: &str,
) -> Compatibility {
    if jar.minecraft.is_empty() {
        return Compatibility::Compatible;
    }
    let Some(game) = version_parts(game_version) else {
        return Compatibility::Unknown;
    };
    let mut unknown = false;
    for spec in &jar.minecraft {
        let result = match jar.minecraft_style {
            Some(RangeStyle::Maven) => maven_matches(spec, &game),
            Some(RangeStyle::Exact) => exact_matches(spec, &game),
            _ => semver_matches(spec, &game),
        };
        match result {
            Some(true) => return Compatibility::Compatible,
            Some(false) => {}
            None => unknown = true,
        }
    }
    if unknown {
        Compatibility::Unknown
    } else {
        Compatibility::Incompatible
    }
}

pub fn loader_compatibility(
    jar: &JarMetadata,
    loader: ModLoader,
    game_version: &str,
) -> Compatibility {
    let has = |kind| jar.loaders.contains(&kind);
    match loader {
        ModLoader::Fabric if has(JarLoader::Fabric) => {
            Compatibility::Compatible
        }
        ModLoader::Quilt if has(JarLoader::Quilt) || has(JarLoader::Fabric) => {
            Compatibility::Compatible
        }
        ModLoader::Forge if has(JarLoader::Forge) => Compatibility::Compatible,
        ModLoader::NeoForge if has(JarLoader::NeoForge) => {
            Compatibility::Compatible
        }
        ModLoader::NeoForge if has(JarLoader::Forge) => {
            match version_parts(game_version) {
                Some(game)
                    if compare_parts(&game, &[1, 20, 1]) == Ordering::Equal =>
                {
                    Compatibility::Compatible
                }
                _ => Compatibility::Unknown,
            }
        }
        _ => Compatibility::Incompatible,
    }
}

pub fn compatibility(
    jar: &JarMetadata,
    loader: ModLoader,
    game_version: &str,
) -> Compatibility {
    match (
        loader_compatibility(jar, loader, game_version),
        minecraft_compatibility(jar, game_version),
    ) {
        (Compatibility::Incompatible, _) | (_, Compatibility::Incompatible) => {
            Compatibility::Incompatible
        }
        (Compatibility::Compatible, Compatibility::Compatible) => {
            Compatibility::Compatible
        }
        _ => Compatibility::Unknown,
    }
}

/// Compares mod versions such as `1.2.10` and `1.2.9`, numbers numerically.
pub fn compare_mod_versions(a: &str, b: &str) -> Ordering {
    let parts = |version: &str| -> Vec<Result<u64, String>> {
        version
            .trim()
            .trim_start_matches(['v', 'V'])
            .split(|character: char| !character.is_ascii_alphanumeric())
            .filter(|part| !part.is_empty())
            .map(|part| part.parse::<u64>().map_err(|_| part.to_lowercase()))
            .collect()
    };
    let (left, right) = (parts(a), parts(b));
    for (left, right) in left.iter().zip(right.iter()) {
        let order = match (left, right) {
            (Ok(left), Ok(right)) => left.cmp(right),
            (Ok(_), Err(_)) => Ordering::Greater,
            (Err(_), Ok(_)) => Ordering::Less,
            (Err(left), Err(right)) => left.cmp(right),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    left.len().cmp(&right.len())
}

fn same_version(a: &str, b: &str) -> bool {
    let clean = |version: &str| {
        version
            .trim()
            .trim_start_matches(['v', 'V'])
            .to_ascii_lowercase()
    };
    !a.trim().is_empty() && clean(a) == clean(b)
}

/// `https://github.com/Owner/Repo/` and `http://github.com/owner/repo.git` are the same.
fn normalized_source(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url.trim()).ok()?;
    let host = parsed.host_str()?.trim_start_matches("www.").to_lowercase();
    let path = parsed
        .path()
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .to_lowercase();
    let mut segments = path.split('/').filter(|part| !part.is_empty());
    let owner = segments.next()?;
    let repository = segments.next();
    Some(match repository {
        Some(repository) => format!("{host}/{owner}/{repository}"),
        None => format!("{host}/{owner}"),
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum ModSource {
    Modrinth {
        project_id: String,
        version_id: String,
    },
    Curseforge {
        project_id: u64,
        file_id: u64,
    },
    Unknown,
}

impl ModSource {
    fn rank(&self) -> u8 {
        match self {
            ModSource::Modrinth { .. } => 2,
            ModSource::Curseforge { .. } => 1,
            ModSource::Unknown => 0,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ModFile {
    pub relative_path: String,
    pub file_name: String,
    pub enabled: bool,
    pub source: ModSource,
    /// The project's name on Modrinth or CurseForge, or the jar's own.
    pub name: String,
    pub version: Option<String>,
    pub mod_ids: Vec<String>,
    pub compatibility: Compatibility,
    #[serde(skip)]
    metadata: Option<JarMetadata>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DuplicateGroup {
    pub name: String,
    pub files: Vec<ModFile>,
    /// The copy to keep: compatible, newest, and managed by Modrinth or CurseForge.
    pub keep: String,
    /// Only when the copy to keep is known to work with this instance.
    pub can_remove: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct ModrinthEquivalent {
    pub relative_path: String,
    pub file_name: String,
    pub name: String,
    pub version: String,
    pub project_id: String,
    pub version_id: String,
    pub modrinth_file_name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ModReport {
    pub game_version: String,
    pub loader: ModLoader,
    pub files: Vec<ModFile>,
    /// File names linked to CurseForge just now.
    pub newly_linked: Vec<String>,
    pub duplicates: Vec<DuplicateGroup>,
    pub modrinth_equivalents: Vec<ModrinthEquivalent>,
    /// CurseForge could be asked about unrecognised files.
    pub curseforge_checked: bool,
}

/// Fingerprints CurseForge didn't know, so they're only asked about once a session.
static UNMATCHED_FINGERPRINTS: LazyLock<Mutex<HashSet<u32>>> =
    LazyLock::new(|| Mutex::new(HashSet::new()));

pub(super) fn curseforge_project_of(project_ref: &str) -> Option<u64> {
    project_ref.strip_prefix("curseforge:")?.parse().ok()
}

fn is_mod_jar(file: &InstanceFile) -> bool {
    let path = file.relative_path.to_ascii_lowercase();
    path.starts_with("mods/")
        && !path["mods/".len()..].contains('/')
        && (path.ends_with(".jar") || path.ends_with(".jar.disabled"))
}

struct Scanned {
    files: Vec<ModFile>,
    game_version: String,
    loader: ModLoader,
}

async fn instance_target(
    instance_id: &str,
    state: &State,
) -> crate::Result<(crate::state::Instance, String, ModLoader)> {
    let instance = instance_rows::get_instance_by_id(instance_id, &state.pool)
        .await?
        .ok_or_else(|| {
            ErrorKind::InputError(format!("unknown instance {instance_id}"))
        })?;
    let set_id = instance.applied_content_set_id.clone().ok_or_else(|| {
        ErrorKind::InputError("this instance has no content yet".to_string())
    })?;
    let set = content_rows::get_content_set(&set_id, &state.pool)
        .await?
        .ok_or_else(|| {
            ErrorKind::InputError(
                "this instance has no content yet".to_string(),
            )
        })?;
    Ok((instance, set.game_version, set.loader))
}

async fn jar_path(
    instance: &crate::state::Instance,
    file: &InstanceFile,
    state: &State,
) -> crate::Result<PathBuf> {
    state
        .content_store
        .instance_path(&instance.path, &content_file_path(file))
        .await
}

/// Lists the instance's mod jars with what's known about each, and links unknown jars
/// to CurseForge when `link_curseforge` is set and there's a confident match.
async fn scan(
    instance_id: &str,
    link_curseforge: bool,
    state: &State,
) -> crate::Result<(Scanned, Vec<String>, bool)> {
    let (instance, game_version, loader) =
        instance_target(instance_id, state).await?;
    let instance_files: Vec<InstanceFile> =
        content_rows::get_instance_files(instance_id, &state.pool)
            .await?
            .into_iter()
            .filter(|file| !file.missing && is_mod_jar(file))
            .collect();

    let hashes: Vec<&str> = instance_files
        .iter()
        .map(|file| file.sha1.as_str())
        .collect();
    let modrinth: HashMap<String, (String, String)> =
        CachedEntry::get_file_many(
            &hashes,
            None,
            &state.pool,
            &state.api_semaphore,
        )
        .await?
        .into_iter()
        .map(|file| (file.hash, (file.project_id, file.version_id)))
        .collect();
    let origins = cf::origins(instance_id, state).await?;

    let mut paths = Vec::with_capacity(instance_files.len());
    for file in &instance_files {
        paths.push(jar_path(&instance, file, state).await?);
    }
    let read_paths = paths.clone();
    let metadata: Vec<Option<JarMetadata>> =
        tokio::task::spawn_blocking(move || {
            read_paths.iter().map(|path| read_metadata(path)).collect()
        })
        .await?;

    let mut sources: Vec<ModSource> = instance_files
        .iter()
        .map(|file| {
            if let Some((project_id, version_id)) = modrinth.get(&file.sha1) {
                return ModSource::Modrinth {
                    project_id: project_id.clone(),
                    version_id: version_id.clone(),
                };
            }
            match origins.get(&file.relative_path) {
                Some((project_ref, file_id)) => {
                    match (
                        curseforge_project_of(project_ref),
                        file_id.parse::<u64>().ok(),
                    ) {
                        (Some(project_id), Some(file_id)) => {
                            ModSource::Curseforge {
                                project_id,
                                file_id,
                            }
                        }
                        _ => ModSource::Unknown,
                    }
                }
                None => ModSource::Unknown,
            }
        })
        .collect();

    let curseforge_available = cf::data_mode().await == DataMode::Live;
    let mut newly_linked = Vec::new();
    if link_curseforge && curseforge_available {
        newly_linked = link_to_curseforge(
            instance_id,
            &instance_files,
            &paths,
            &metadata,
            &mut sources,
            state,
        )
        .await?;
    }

    let mut names: HashMap<String, String> = HashMap::new();
    let modrinth_ids: Vec<&str> = sources
        .iter()
        .filter_map(|source| match source {
            ModSource::Modrinth { project_id, .. } => Some(project_id.as_str()),
            _ => None,
        })
        .collect();
    if !modrinth_ids.is_empty() {
        for project in CachedEntry::get_project_many(
            &modrinth_ids,
            None,
            &state.pool,
            &state.api_semaphore,
        )
        .await
        .unwrap_or_default()
        {
            names.insert(project.id.clone(), project.title.clone());
        }
    }
    let curseforge_ids: Vec<u64> = sources
        .iter()
        .filter_map(|source| match source {
            ModSource::Curseforge { project_id, .. } => Some(*project_id),
            _ => None,
        })
        .collect();
    if curseforge_available && !curseforge_ids.is_empty() {
        for project in cf::fetch_projects_by_id(&curseforge_ids, state)
            .await
            .unwrap_or_default()
        {
            names.insert(format!("curseforge:{}", project.id), project.name);
        }
    }

    let files = instance_files
        .into_iter()
        .zip(sources)
        .zip(metadata)
        .map(|((file, source), metadata)| {
            let project_name = match &source {
                ModSource::Modrinth { project_id, .. } => {
                    names.get(project_id).cloned()
                }
                ModSource::Curseforge { project_id, .. } => {
                    names.get(&format!("curseforge:{project_id}")).cloned()
                }
                ModSource::Unknown => None,
            };
            let name = project_name
                .or_else(|| metadata.as_ref().and_then(|jar| jar.name.clone()))
                .unwrap_or_else(|| file.file_name.clone());
            let compatibility =
                metadata.as_ref().map_or(Compatibility::Unknown, |jar| {
                    compatibility(jar, loader, &game_version)
                });
            ModFile {
                relative_path: file.relative_path,
                file_name: file.file_name,
                enabled: file.enabled,
                source,
                name,
                version: metadata.as_ref().and_then(|jar| jar.version.clone()),
                mod_ids: metadata
                    .as_ref()
                    .map(|jar| jar.mod_ids.clone())
                    .unwrap_or_default(),
                compatibility,
                metadata,
            }
        })
        .collect();
    Ok((
        Scanned {
            files,
            game_version,
            loader,
        },
        newly_linked,
        curseforge_available,
    ))
}

/// CurseForge tags files with the loaders they're for.
fn curseforge_loaders(tags: &[String]) -> Vec<JarLoader> {
    tags.iter()
        .filter_map(|tag| match tag.to_ascii_lowercase().as_str() {
            "fabric" => Some(JarLoader::Fabric),
            "quilt" => Some(JarLoader::Quilt),
            "forge" => Some(JarLoader::Forge),
            "neoforge" => Some(JarLoader::NeoForge),
            _ => None,
        })
        .collect()
}

/// An exact fingerprint match only links a jar when the loaders CurseForge lists for
/// the file agree with the jar's own metadata.
fn confident_curseforge_match(
    metadata: Option<&JarMetadata>,
    curseforge_tags: &[String],
) -> bool {
    let listed = curseforge_loaders(curseforge_tags);
    match metadata {
        Some(jar) => {
            listed.is_empty()
                || listed.iter().any(|loader| jar.loaders.contains(loader))
        }
        None => false,
    }
}

async fn link_to_curseforge(
    instance_id: &str,
    files: &[InstanceFile],
    paths: &[PathBuf],
    metadata: &[Option<JarMetadata>],
    sources: &mut [ModSource],
    state: &State,
) -> crate::Result<Vec<String>> {
    let skipped: HashSet<u32> = UNMATCHED_FINGERPRINTS
        .lock()
        .map(|set| set.clone())
        .unwrap_or_default();
    let mut candidates = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        if *source != ModSource::Unknown || metadata[index].is_none() {
            continue;
        }
        let path = paths[index].clone();
        let fingerprint = tokio::task::spawn_blocking(move || {
            std::fs::read(&path)
                .ok()
                .map(|bytes| super::curseforge_export::fingerprint(&bytes))
        })
        .await?;
        if let Some(fingerprint) = fingerprint
            && !skipped.contains(&fingerprint)
        {
            candidates.push((index, fingerprint));
        }
    }
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let fingerprints: Vec<u32> = candidates
        .iter()
        .map(|(_, fingerprint)| *fingerprint)
        .collect();
    let matches = cf::fetch_fingerprint_matches(&fingerprints, state).await?;
    if let Ok(mut set) = UNMATCHED_FINGERPRINTS.lock() {
        for fingerprint in &fingerprints {
            if !matches.contains_key(fingerprint) {
                set.insert(*fingerprint);
            }
        }
    }
    let file_ids: Vec<u64> =
        matches.values().map(|(_, file_id)| *file_id).collect();
    let curseforge_files: HashMap<u64, cf::ProjectFile> =
        cf::fetch_files_by_id(&file_ids, state)
            .await?
            .into_iter()
            .map(|file| (file.id, file))
            .collect();

    let mut linked = Vec::new();
    for (index, fingerprint) in candidates {
        let Some((project_id, file_id)) = matches.get(&fingerprint).copied()
        else {
            continue;
        };
        let Some(curseforge_file) = curseforge_files.get(&file_id) else {
            continue;
        };
        if curseforge_file.mod_id != project_id
            || !confident_curseforge_match(
                metadata[index].as_ref(),
                &curseforge_file.game_versions,
            )
        {
            continue;
        }
        cf::record_origin(
            instance_id,
            &files[index].relative_path,
            &cf::curseforge_ref(project_id),
            &file_id.to_string(),
            state,
        )
        .await?;
        sources[index] = ModSource::Curseforge {
            project_id,
            file_id,
        };
        linked.push(files[index].file_name.clone());
    }
    Ok(linked)
}

/// The ids two jars must share to be the same mod, plus their project on Modrinth or
/// CurseForge.
fn identity_keys(file: &ModFile) -> Vec<String> {
    let mut keys: Vec<String> = file
        .mod_ids
        .iter()
        .filter(|id| !is_built_in(id))
        .map(|id| format!("mod:{id}"))
        .collect();
    match &file.source {
        ModSource::Modrinth { project_id, .. } => {
            keys.push(format!("modrinth:{project_id}"));
        }
        ModSource::Curseforge { project_id, .. } => {
            keys.push(format!("curseforge:{project_id}"));
        }
        ModSource::Unknown => {}
    }
    keys
}

fn keep_order(a: &ModFile, b: &ModFile) -> Ordering {
    let compatibility_rank = |file: &ModFile| match file.compatibility {
        Compatibility::Compatible => 2,
        Compatibility::Unknown => 1,
        Compatibility::Incompatible => 0,
    };
    compatibility_rank(b)
        .cmp(&compatibility_rank(a))
        .then_with(|| match (&a.version, &b.version) {
            (Some(left), Some(right)) => compare_mod_versions(right, left),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        })
        .then_with(|| b.source.rank().cmp(&a.source.rank()))
        .then_with(|| a.relative_path.cmp(&b.relative_path))
}

/// Enabled jars that are the same mod. Files only count as the same mod when they
/// declare the same mod id or belong to the same project, never because their names
/// look alike.
pub fn find_duplicates(files: &[ModFile]) -> Vec<DuplicateGroup> {
    let enabled: Vec<&ModFile> =
        files.iter().filter(|file| file.enabled).collect();
    let mut parent: Vec<usize> = (0..enabled.len()).collect();
    fn root(parent: &mut [usize], mut index: usize) -> usize {
        while parent[index] != index {
            parent[index] = parent[parent[index]];
            index = parent[index];
        }
        index
    }
    let mut owner: HashMap<String, usize> = HashMap::new();
    for (index, file) in enabled.iter().enumerate() {
        for key in identity_keys(file) {
            match owner.get(&key) {
                Some(&other) => {
                    let (a, b) =
                        (root(&mut parent, index), root(&mut parent, other));
                    if a != b {
                        parent[a] = b;
                    }
                }
                None => {
                    owner.insert(key, index);
                }
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<ModFile>> = BTreeMap::new();
    for (index, file) in enabled.into_iter().enumerate() {
        let group = root(&mut parent, index);
        groups.entry(group).or_default().push(file.clone());
    }
    groups
        .into_values()
        .filter(|files| files.len() > 1)
        .map(|mut files| {
            files.sort_by(keep_order);
            let keep = &files[0];
            DuplicateGroup {
                name: keep.name.clone(),
                keep: keep.relative_path.clone(),
                can_remove: keep.compatibility == Compatibility::Compatible,
                files,
            }
        })
        .collect()
}

pub(super) fn modrinth_loader_names(
    loader: ModLoader,
) -> &'static [&'static str] {
    match loader {
        ModLoader::Fabric => &["fabric"],
        ModLoader::Quilt => &["quilt", "fabric"],
        ModLoader::Forge => &["forge"],
        ModLoader::NeoForge => &["neoforge"],
        ModLoader::Vanilla => &[],
    }
}

/// The same version of a CurseForge file's mod on Modrinth, for this Minecraft version
/// and loader. Both projects have to link the same source code.
async fn modrinth_equivalents(
    scanned: &Scanned,
    state: &State,
) -> crate::Result<Vec<ModrinthEquivalent>> {
    let candidates: Vec<(&ModFile, u64)> = scanned
        .files
        .iter()
        .filter_map(|file| match &file.source {
            ModSource::Curseforge { project_id, .. }
                if file.version.is_some() =>
            {
                Some((file, *project_id))
            }
            _ => None,
        })
        .collect();
    if candidates.is_empty() || cf::data_mode().await != DataMode::Live {
        return Ok(Vec::new());
    }
    let ids: Vec<u64> = candidates.iter().map(|(_, id)| *id).collect();
    let projects: HashMap<u64, cf::Project> =
        cf::fetch_projects_by_id(&ids, state)
            .await?
            .into_iter()
            .map(|project| (project.id, project))
            .collect();
    let loaders = modrinth_loader_names(scanned.loader);
    let mut found = Vec::new();
    for (file, project_id) in candidates {
        let Some(curseforge) = projects.get(&project_id) else {
            continue;
        };
        let Some(source) = curseforge
            .links
            .source_url
            .as_deref()
            .and_then(normalized_source)
        else {
            continue;
        };
        let Ok(Some(project)) = CachedEntry::get_project(
            &curseforge.slug,
            None,
            &state.pool,
            &state.api_semaphore,
        )
        .await
        else {
            continue;
        };
        if project.source_url.as_deref().and_then(normalized_source)
            != Some(source)
        {
            continue;
        }
        let Ok(Some(versions)) = CachedEntry::get_project_versions(
            &project.id,
            None,
            &state.pool,
            &state.api_semaphore,
        )
        .await
        else {
            continue;
        };
        let installed_version = file.version.clone().unwrap_or_default();
        let Some(version) = versions.into_iter().find(|version| {
            version.game_versions.contains(&scanned.game_version)
                && version
                    .loaders
                    .iter()
                    .any(|loader| loaders.contains(&loader.as_str()))
                && same_version(&version.version_number, &installed_version)
        }) else {
            continue;
        };
        let Some(primary) = version
            .files
            .iter()
            .find(|file| file.primary)
            .or(version.files.first())
        else {
            continue;
        };
        found.push(ModrinthEquivalent {
            relative_path: file.relative_path.clone(),
            file_name: file.file_name.clone(),
            name: project.title.clone(),
            version: version.version_number.clone(),
            project_id: project.id.clone(),
            version_id: version.id.clone(),
            modrinth_file_name: primary.filename.clone(),
        });
    }
    Ok(found)
}

/// Checks an instance's mods: links what CurseForge recognises, and lists duplicates
/// and CurseForge files that are on Modrinth at the same version.
pub async fn check(instance_id: &str) -> crate::Result<ModReport> {
    let state = State::get().await?;
    let (scanned, newly_linked, curseforge_checked) =
        scan(instance_id, true, &state).await?;
    let duplicates = find_duplicates(&scanned.files);
    let modrinth_equivalents = modrinth_equivalents(&scanned, &state)
        .await
        .unwrap_or_default();
    Ok(ModReport {
        game_version: scanned.game_version,
        loader: scanned.loader,
        files: scanned.files,
        newly_linked,
        duplicates,
        modrinth_equivalents,
        curseforge_checked,
    })
}

/// Links an instance's unknown mods to CurseForge after an import or install, without
/// changing any file.
pub(crate) fn link_in_background(instance_id: String) {
    tokio::spawn(async move {
        let Ok(state) = State::get().await else {
            return;
        };
        if let Err(error) = scan(&instance_id, true, &state).await {
            tracing::warn!("Couldn't check the new instance's mods: {error}");
        }
    });
}

/// Removes one copy of a duplicated mod, keeping another that works with the instance.
/// A snapshot is taken first, and its id is returned so the removal can be undone.
pub async fn remove_duplicate(
    instance_id: &str,
    remove_path: &str,
    keep_path: &str,
) -> crate::Result<String> {
    let state = State::get().await?;
    let (scanned, _, _) = scan(instance_id, false, &state).await?;
    let groups = find_duplicates(&scanned.files);
    let Some(group) = groups.iter().find(|group| {
        group
            .files
            .iter()
            .any(|file| file.relative_path == remove_path)
            && group
                .files
                .iter()
                .any(|file| file.relative_path == keep_path)
    }) else {
        bail!(ErrorKind::InputError(
            "those files aren't copies of the same mod any more".to_string()
        ));
    };
    if remove_path == keep_path {
        bail!(ErrorKind::InputError(
            "the copy to keep can't also be removed".to_string()
        ));
    }
    let keep = group
        .files
        .iter()
        .find(|file| file.relative_path == keep_path)
        .ok_or_else(|| ErrorKind::InputError("unknown file".to_string()))?;
    if keep.compatibility != Compatibility::Compatible || !keep.enabled {
        bail!(ErrorKind::InputError(format!(
            "{} isn't known to work with this instance, so the other copy stays",
            keep.file_name
        )));
    }
    let snapshot = operations::create_snapshot(
        instance_id,
        &format!("Before removing a duplicate of {}", group.name),
    )
    .await?;
    crate::api::instance::remove_project(instance_id, remove_path).await?;
    cf::forget_origin(instance_id, remove_path, &state).await?;
    Ok(snapshot)
}

fn provided_ids(files: &[ModFile], except: &str) -> HashSet<String> {
    let mut ids: HashSet<String> =
        BUILT_IN_IDS.iter().map(|id| id.to_string()).collect();
    for file in files
        .iter()
        .filter(|file| file.enabled && file.relative_path != except)
    {
        if let Some(jar) = &file.metadata {
            ids.extend(jar.mod_ids.iter().cloned());
            ids.extend(jar.bundled_ids.iter().cloned());
        }
    }
    ids
}

/// What each jar says about itself, by its SHA-1, so Play doesn't read every jar again.
static METADATA: LazyLock<Mutex<HashMap<String, Option<JarMetadata>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) struct ModJars {
    pub game_version: String,
    pub loader: ModLoader,
    /// Turned off or not.
    pub jars: Vec<(InstanceFile, Option<JarMetadata>)>,
}

/// The instance's mod jars with what each says about itself.
pub(crate) async fn mod_jars(
    instance_id: &str,
    state: &State,
) -> crate::Result<ModJars> {
    let (instance, game_version, loader) =
        instance_target(instance_id, state).await?;
    let files: Vec<InstanceFile> =
        content_rows::get_instance_files(instance_id, &state.pool)
            .await?
            .into_iter()
            .filter(|file| !file.missing && is_mod_jar(file))
            .collect();
    let unread: Vec<&InstanceFile> = {
        let known = METADATA.lock().unwrap_or_else(PoisonError::into_inner);
        files
            .iter()
            .filter(|file| !known.contains_key(&file.sha1))
            .collect()
    };
    let mut paths = Vec::with_capacity(unread.len());
    for file in unread {
        paths
            .push((file.sha1.clone(), jar_path(&instance, file, state).await?));
    }
    let read = tokio::task::spawn_blocking(move || {
        paths
            .into_iter()
            .map(|(sha1, path)| (sha1, read_metadata(&path)))
            .collect::<Vec<_>>()
    })
    .await?;
    let mut known = METADATA.lock().unwrap_or_else(PoisonError::into_inner);
    known.extend(read);
    let jars = files
        .into_iter()
        .map(|file| {
            let metadata = known.get(&file.sha1).cloned().flatten();
            (file, metadata)
        })
        .collect();
    Ok(ModJars {
        game_version,
        loader,
        jars,
    })
}

#[derive(Clone, Debug, Serialize)]
pub struct ModrinthMatch {
    pub project_id: String,
    pub slug: String,
    pub name: String,
    pub icon_url: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MissingRequirement {
    /// The missing mod's id, as the mods that need it write it.
    pub id: String,
    /// The turned-on mods that need it.
    pub needed_by: Vec<String>,
    /// The Modrinth project that's almost surely it, with a version for the instance.
    pub modrinth: Option<ModrinthMatch>,
    /// A turned-off mod in the instance that provides it, which is looked up instead.
    pub turned_off: Option<TurnedOffMod>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TurnedOffMod {
    pub path: String,
    pub name: String,
}

/// A turned-off mod that provides `id`.
fn turned_off_provider(jars: &ModJars, id: &str) -> Option<TurnedOffMod> {
    jars.jars.iter().filter(|(file, _)| !file.enabled).find_map(
        |(file, jar)| {
            let jar = jar.as_ref()?;
            jar.mod_ids
                .iter()
                .chain(&jar.bundled_ids)
                .any(|provided| provided == id)
                .then(|| TurnedOffMod {
                    path: file.relative_path.clone(),
                    name: jar
                        .name
                        .clone()
                        .unwrap_or_else(|| file.file_name.clone()),
                })
        },
    )
}

/// Mod ids that turned-on mods need and no turned-on mod provides, each with the mods
/// that need it.
fn find_missing(jars: &ModJars) -> BTreeMap<String, Vec<String>> {
    let enabled: Vec<&(InstanceFile, Option<JarMetadata>)> =
        jars.jars.iter().filter(|(file, _)| file.enabled).collect();
    let mut provided: HashSet<&str> = BUILT_IN_IDS.into_iter().collect();
    for (_, jar) in &enabled {
        if let Some(jar) = jar {
            provided.extend(
                jar.mod_ids
                    .iter()
                    .chain(&jar.bundled_ids)
                    .map(String::as_str),
            );
        }
    }
    let mut missing: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (file, jar) in enabled {
        let Some(jar) = jar else { continue };
        if loader_compatibility(jar, jars.loader, &jars.game_version)
            == Compatibility::Incompatible
        {
            continue;
        }
        for id in jar.requirements(jars.loader) {
            if !provided.contains(id) {
                missing
                    .entry(id.to_string())
                    .or_default()
                    .push(jar.name.clone().unwrap_or(file.file_name.clone()));
            }
        }
    }
    missing
}

#[derive(serde::Deserialize)]
struct SearchHit {
    project_id: String,
    slug: String,
    title: String,
    icon_url: Option<String>,
}

#[derive(serde::Deserialize)]
struct SearchResults {
    hits: Vec<SearchHit>,
}

/// Mod ids rarely match a Modrinth slug exactly (`architectury` is `architectury-api`),
/// so the top result also counts when its slug or title is the id followed by API or Lib.
/// Anything longer is usually another mod for it, such as an addon or a translation.
fn best_match(id: &str, hits: Vec<SearchHit>) -> Option<SearchHit> {
    let key = super::installed_identity::name_key(id);
    if key.len() < 3 {
        return None;
    }
    let keys = |hit: &SearchHit| {
        [
            super::installed_identity::name_key(&hit.slug),
            super::installed_identity::name_key(&hit.title),
        ]
    };
    let exact = hits.iter().position(|hit| keys(hit).contains(&key));
    let index = exact.or_else(|| {
        hits.first()
            .is_some_and(|hit| {
                keys(hit).iter().any(|name| {
                    name.strip_prefix(&key)
                        .is_some_and(|rest| matches!(rest, "api" | "lib"))
                })
            })
            .then_some(0)
    })?;
    hits.into_iter().nth(index)
}

async fn find_on_modrinth(
    id: &str,
    jars: &ModJars,
    state: &State,
) -> crate::Result<Option<ModrinthMatch>> {
    let loaders = modrinth_loader_names(jars.loader)
        .iter()
        .map(|loader| format!("\"categories:{loader}\""))
        .collect::<Vec<_>>()
        .join(",");
    let facets = format!(
        "[[\"project_type:mod\"],[{loaders}],[\"versions:{}\"]]",
        jars.game_version
    );
    let results: SearchResults = crate::util::fetch::fetch_json(
        reqwest::Method::GET,
        &format!(
            "{}search?query={}&limit=5&facets={}",
            env!("MODRINTH_API_URL"),
            urlencoding::encode(id),
            urlencoding::encode(&facets)
        ),
        None,
        None,
        Some("/v2/search"),
        &state.api_semaphore,
        &state.pool,
    )
    .await?;
    Ok(best_match(id, results.hits).map(|hit| ModrinthMatch {
        project_id: hit.project_id,
        slug: hit.slug,
        name: hit.title,
        icon_url: hit.icon_url,
    }))
}

/// Mods the instance's turned-on mods need that aren't installed or are turned off.
pub async fn missing_requirements(
    instance_id: &str,
) -> crate::Result<Vec<MissingRequirement>> {
    let state = State::get().await?;
    let jars = mod_jars(instance_id, &state).await?;
    let mut found = Vec::new();
    for (index, (id, needed_by)) in find_missing(&jars).into_iter().enumerate()
    {
        let turned_off = turned_off_provider(&jars, &id);
        let modrinth = if turned_off.is_none() && index < MAX_LOOKUPS {
            find_on_modrinth(&id, &jars, &state)
                .await
                .unwrap_or_else(|error| {
                    tracing::warn!(
                        "Couldn't look {id} up on Modrinth: {error}"
                    );
                    None
                })
        } else {
            None
        };
        found.push(MissingRequirement {
            id,
            needed_by,
            modrinth,
            turned_off,
        });
    }
    Ok(found)
}

#[derive(Clone, Debug, Serialize)]
pub struct SwitchReport {
    pub snapshot_id: String,
    pub new_path: String,
}

/// Replaces a CurseForge file with the same version from Modrinth, after checking the
/// Modrinth jar is the same mod, works with this instance and needs nothing missing.
pub async fn switch_to_modrinth(
    instance_id: &str,
    relative_path: &str,
    version_id: &str,
) -> crate::Result<SwitchReport> {
    let state = State::get().await?;
    let (scanned, _, _) = scan(instance_id, false, &state).await?;
    let file = scanned
        .files
        .iter()
        .find(|file| file.relative_path == relative_path)
        .ok_or_else(|| {
            ErrorKind::InputError("that mod isn't in this instance".to_string())
        })?;
    let current = file.metadata.clone().ok_or_else(|| {
        ErrorKind::InputError(
            "Pawrinth can't read that mod's details".to_string(),
        )
    })?;
    if !matches!(file.source, ModSource::Curseforge { .. }) {
        bail!(ErrorKind::InputError(
            "only mods from CurseForge are switched to Modrinth".to_string()
        ));
    }
    let version = CachedEntry::get_version(
        version_id,
        None,
        &state.pool,
        &state.api_semaphore,
    )
    .await?
    .ok_or_else(|| {
        ErrorKind::InputError("Modrinth couldn't find that version".to_string())
    })?;
    let loaders = modrinth_loader_names(scanned.loader);
    if !version.game_versions.contains(&scanned.game_version)
        || !version
            .loaders
            .iter()
            .any(|loader| loaders.contains(&loader.as_str()))
    {
        bail!(ErrorKind::InputError(
            "that Modrinth version isn't for this Minecraft version and loader"
                .to_string()
        ));
    }
    let primary = version
        .files
        .iter()
        .find(|file| file.primary)
        .or(version.files.first())
        .ok_or_else(|| {
            ErrorKind::InputError("that version has no file".to_string())
        })?;
    let staging = state.directories.caches_dir();
    crate::util::io::create_dir_all(&staging).await?;
    let downloaded = crate::util::fetch::fetch_file(
        &primary.url,
        primary.hashes.get("sha1").map(String::as_str),
        None,
        None,
        &state.fetch_semaphore,
        &state.pool,
        None,
        &staging,
    )
    .await?;
    let downloaded_path = downloaded.path().to_path_buf();
    let replacement =
        tokio::task::spawn_blocking(move || read_metadata(&downloaded_path))
            .await?
            .ok_or_else(|| {
                ErrorKind::InputError(
                    "the Modrinth file isn't a mod Pawrinth can read"
                        .to_string(),
                )
            })?;
    drop(downloaded);
    if !replacement
        .mod_ids
        .iter()
        .any(|id| current.mod_ids.contains(id))
    {
        bail!(ErrorKind::InputError(format!(
            "the Modrinth file doesn't declare the same mod as {}, so it stays as it is",
            file.file_name
        )));
    }
    if compatibility(&replacement, scanned.loader, &scanned.game_version)
        == Compatibility::Incompatible
    {
        bail!(ErrorKind::InputError(
            "the Modrinth file doesn't work with this instance".to_string()
        ));
    }
    let provided = provided_ids(&scanned.files, relative_path);
    let current_needs = current.requirements(scanned.loader);
    let missing: Vec<&str> = replacement
        .requirements(scanned.loader)
        .into_iter()
        .filter(|id| !current_needs.contains(id) && !provided.contains(*id))
        .collect();
    if !missing.is_empty() {
        bail!(ErrorKind::InputError(format!(
            "the Modrinth file also needs {}, which isn't installed",
            missing.join(", ")
        )));
    }

    let snapshot = operations::create_snapshot(
        instance_id,
        &format!("Before switching {} to Modrinth", file.name),
    )
    .await?;
    crate::api::instance::remove_project(instance_id, relative_path).await?;
    cf::forget_origin(instance_id, relative_path, &state).await?;
    let added: crate::Result<String> = async {
        let new_path = crate::api::instance::add_project_from_version(
            instance_id,
            version_id,
            crate::util::fetch::DownloadReason::Standalone,
            None,
        )
        .await?;
        if file.enabled {
            return Ok(new_path);
        }
        crate::api::instance::toggle_disable_project(
            instance_id,
            &new_path,
            Some(false),
        )
        .await
    }
    .await;
    match added {
        Ok(new_path) => Ok(SwitchReport {
            snapshot_id: snapshot,
            new_path,
        }),
        Err(error) => {
            let items = operations::preview_restore(&snapshot).await?;
            let ordinals: Vec<i64> =
                items.iter().map(|item| item.ordinal).collect();
            operations::restore(&snapshot, &ordinals, &[]).await?;
            Err(ErrorKind::InputError(format!(
                "the Modrinth version couldn't be installed, so the CurseForge file was put back: {error}"
            ))
            .into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_off_mod_is_offered_before_a_download() {
        let jar = |path: &str, enabled: bool, id: &str, needs: &[&str]| {
            (
                InstanceFile {
                    id: path.to_string(),
                    instance_id: "test".to_string(),
                    relative_path: path.to_string(),
                    file_name: path.to_string(),
                    enabled,
                    sha1: path.to_string(),
                    size: 0,
                    missing: false,
                    added_at: chrono::Utc::now(),
                    modified_at: chrono::Utc::now(),
                },
                Some(JarMetadata {
                    loaders: vec![JarLoader::Fabric],
                    mod_ids: vec![id.to_string()],
                    name: Some(id.to_string()),
                    requires: needs
                        .iter()
                        .map(|need| (JarLoader::Fabric, need.to_string()))
                        .collect(),
                    ..JarMetadata::default()
                }),
            )
        };
        let jars = ModJars {
            game_version: "1.21.1".to_string(),
            loader: ModLoader::Fabric,
            jars: vec![
                jar("mods/app.jar", true, "app", &["lib", "gone"]),
                jar("mods/lib.jar", false, "lib", &[]),
            ],
        };
        let missing = find_missing(&jars);
        assert_eq!(missing.keys().collect::<Vec<_>>(), ["gone", "lib"]);
        assert_eq!(
            turned_off_provider(&jars, "lib").map(|found| found.path),
            Some("mods/lib.jar".to_string())
        );
        assert!(turned_off_provider(&jars, "gone").is_none());
    }

    use std::io::Write;

    fn jar(
        files: &[(&str, &str)],
    ) -> zip::ZipArchive<std::io::Cursor<Vec<u8>>> {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, text) in files {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(text.as_bytes()).unwrap();
        }
        let bytes = writer.finish().unwrap().into_inner();
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap()
    }

    #[test]
    fn fabric_metadata_is_read() {
        let mut archive = jar(&[(
            "fabric.mod.json",
            r#"{ "id": "sodium", "name": "Sodium", "version": "0.5.3",
                "depends": { "minecraft": ">=1.20 <1.21", "fabricloader": ">=0.14", "fabric-api": "*" },
                "provides": ["indium-compat"] }"#,
        )]);
        let metadata = metadata_from_archive(&mut archive, 0);
        assert_eq!(metadata.loaders, [JarLoader::Fabric]);
        assert_eq!(metadata.mod_ids, ["sodium"]);
        assert_eq!(metadata.bundled_ids, ["indium-compat"]);
        assert_eq!(metadata.version.as_deref(), Some("0.5.3"));
        assert_eq!(metadata.requirements(ModLoader::Fabric), ["fabric-api"]);
        assert!(metadata.requirements(ModLoader::Forge).is_empty());
        assert_eq!(
            minecraft_compatibility(&metadata, "1.20.1"),
            Compatibility::Compatible
        );
        assert_eq!(
            minecraft_compatibility(&metadata, "1.21"),
            Compatibility::Incompatible
        );
    }

    #[test]
    fn forge_metadata_is_read_with_its_manifest_version() {
        let mut archive = jar(&[
            (
                "META-INF/mods.toml",
                r#"modLoader="javafml"
loaderVersion="[47,)"
[[mods]]
modId="jei"
version="${file.jarVersion}"
displayName="Just Enough Items"
[[dependencies.jei]]
modId="forge"
mandatory=true
versionRange="[47,)"
[[dependencies.jei]]
modId="minecraft"
mandatory=true
versionRange="[1.20.1,1.20.2)"
[[dependencies.jei]]
modId="architectury"
type="required"
versionRange="*"
[[dependencies.jei]]
modId="serverstuff"
mandatory=true
side="SERVER"
"#,
            ),
            (
                "META-INF/MANIFEST.MF",
                "Manifest-Version: 1.0\r\nImplementation-Version: 15.2.0.27\r\n",
            ),
        ]);
        let metadata = metadata_from_archive(&mut archive, 0);
        assert_eq!(metadata.loaders, [JarLoader::Forge]);
        assert_eq!(metadata.mod_ids, ["jei"]);
        assert_eq!(metadata.version.as_deref(), Some("15.2.0.27"));
        assert_eq!(metadata.requirements(ModLoader::Forge), ["architectury"]);
        assert_eq!(
            compatibility(&metadata, ModLoader::Forge, "1.20.1"),
            Compatibility::Compatible
        );
        assert_eq!(
            compatibility(&metadata, ModLoader::Forge, "1.20.4"),
            Compatibility::Incompatible
        );
        assert_eq!(
            compatibility(&metadata, ModLoader::Fabric, "1.20.1"),
            Compatibility::Incompatible
        );
        assert_eq!(
            compatibility(&metadata, ModLoader::NeoForge, "1.20.1"),
            Compatibility::Compatible
        );
    }

    #[test]
    fn a_neoforge_dependency_without_a_type_is_required() {
        let mut archive = jar(&[(
            "META-INF/neoforge.mods.toml",
            r#"modLoader="javafml"
loaderVersion="[4,)"
[[mods]]
modId="create"
version="6.0.0"
[[dependencies.create]]
modId="neoforge"
versionRange="[21.1,)"
[[dependencies.create]]
modId="ponder"
versionRange="[1,)"
[[dependencies.create]]
modId="jei"
type="optional"
"#,
        )]);
        let metadata = metadata_from_archive(&mut archive, 0);
        assert_eq!(metadata.requirements(ModLoader::NeoForge), ["ponder"]);
    }

    #[test]
    fn a_jar_that_only_carries_a_mod_counts_as_that_mod() {
        let inner = jar(&[(
            "META-INF/mods.toml",
            r#"modLoader="kotlinforforge"
loaderVersion="[4,)"
[[mods]]
modId="kotlinforforge"
displayName="Kotlin for Forge"
version="4.12.0"
"#,
        )])
        .into_inner()
        .into_inner();
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        writer
            .start_file("META-INF/jarjar/metadata.json", options)
            .unwrap();
        writer
            .write_all(
                br#"{ "jars": [{ "path": "META-INF/jarjar/kffmod-4.12.0.jar" }] }"#,
            )
            .unwrap();
        writer
            .start_file("META-INF/jarjar/kffmod-4.12.0.jar", options)
            .unwrap();
        writer.write_all(&inner).unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        let mut archive =
            zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let metadata = metadata_from_archive(&mut archive, 0);
        assert_eq!(metadata.mod_ids, ["kotlinforforge"]);
        assert_eq!(metadata.loaders, [JarLoader::Forge]);
        assert_eq!(metadata.name.as_deref(), Some("Kotlin for Forge"));
    }

    #[test]
    fn old_forge_mods_use_mcmod_info() {
        let mut archive = jar(&[(
            "mcmod.info",
            r#"[{ "modid": "ironchest", "name": "Iron Chests", "version": "7.0.72", "mcversion": "1.12.2" }]"#,
        )]);
        let metadata = metadata_from_archive(&mut archive, 0);
        assert_eq!(metadata.loaders, [JarLoader::Forge]);
        assert_eq!(metadata.mod_ids, ["ironchest"]);
        assert_eq!(
            compatibility(&metadata, ModLoader::Forge, "1.12.2"),
            Compatibility::Compatible
        );
        assert_eq!(
            compatibility(&metadata, ModLoader::Forge, "1.7.10"),
            Compatibility::Incompatible
        );
    }

    #[test]
    fn jars_without_mod_metadata_are_not_mods() {
        let mut archive = jar(&[("com/example/Library.class", "x")]);
        assert!(metadata_from_archive(&mut archive, 0).mod_ids.is_empty());
    }

    #[test]
    fn quilt_instances_run_fabric_mods() {
        let metadata = JarMetadata {
            loaders: vec![JarLoader::Fabric],
            mod_ids: vec!["a".to_string()],
            ..JarMetadata::default()
        };
        assert_eq!(
            loader_compatibility(&metadata, ModLoader::Quilt, "1.20.1"),
            Compatibility::Compatible
        );
        assert_eq!(
            loader_compatibility(&metadata, ModLoader::Forge, "1.20.1"),
            Compatibility::Incompatible
        );
    }

    #[test]
    fn fabric_predicates() {
        let game = version_parts("1.20.1").unwrap();
        for (predicate, expected) in [
            ("*", true),
            ("1.20.1", true),
            ("1.20", false),
            ("~1.20", true),
            ("~1.20.1", true),
            ("~1.19", false),
            ("^1.19", true),
            ("1.20.x", true),
            ("1.19.x", false),
            (">=1.20- <1.21-", true),
            (">1.20.1", false),
            ("<=1.20.1", true),
        ] {
            assert_eq!(
                semver_matches(predicate, &game),
                Some(expected),
                "{predicate}"
            );
        }
        assert_eq!(semver_matches("23w31a", &game), None);
    }

    #[test]
    fn maven_ranges() {
        let game = version_parts("1.20.1").unwrap();
        for (spec, expected) in [
            ("[1.20.1,1.21)", true),
            ("[1.20,)", true),
            ("(1.20.1,)", false),
            ("[1.20.1]", true),
            ("[1.19,1.20),[1.20.1,1.20.2)", true),
            ("[1.21,)", false),
            ("1.20.1", true),
        ] {
            assert_eq!(maven_matches(spec, &game), Some(expected), "{spec}");
        }
        assert_eq!(maven_matches("${mcversion}", &game), None);
    }

    #[test]
    fn exact_versions() {
        let game = version_parts("1.12.2").unwrap();
        assert_eq!(exact_matches("1.12.2", &game), Some(true));
        assert_eq!(exact_matches("1.12", &game), Some(false));
        assert_eq!(exact_matches("[1.12,1.13)", &game), Some(true));
        assert_eq!(exact_matches("${mcversion}", &game), None);
    }

    #[test]
    fn mod_versions_compare_numerically() {
        assert_eq!(compare_mod_versions("1.2.10", "1.2.9"), Ordering::Greater);
        assert_eq!(
            compare_mod_versions("v0.29.3+1.16", "0.25.4+1.16"),
            Ordering::Greater
        );
        assert_eq!(compare_mod_versions("1.0", "1.0.1"), Ordering::Less);
        assert!(same_version("v15.2.0.27", "15.2.0.27"));
        assert!(!same_version("", ""));
    }

    #[test]
    fn source_links_are_compared_loosely() {
        assert_eq!(
            normalized_source("https://github.com/CaffeineMC/sodium-fabric/"),
            normalized_source(
                "http://www.github.com/caffeinemc/Sodium-Fabric.git"
            )
        );
        assert_ne!(
            normalized_source("https://github.com/a/one"),
            normalized_source("https://github.com/a/two")
        );
    }

    fn file(
        path: &str,
        ids: &[&str],
        version: &str,
        source: ModSource,
        compatibility: Compatibility,
    ) -> ModFile {
        ModFile {
            relative_path: path.to_string(),
            file_name: path.trim_start_matches("mods/").to_string(),
            enabled: true,
            source,
            name: ids.first().copied().unwrap_or("mod").to_string(),
            version: Some(version.to_string()),
            mod_ids: ids.iter().map(|id| id.to_string()).collect(),
            compatibility,
            metadata: None,
        }
    }

    #[test]
    fn copies_of_one_mod_from_both_sites_are_duplicates() {
        let files = vec![
            file(
                "mods/fabric-api-0.25.4.jar",
                &["fabric-api"],
                "0.25.4+1.16",
                ModSource::Unknown,
                Compatibility::Compatible,
            ),
            file(
                "mods/fabric-api-0.29.3.jar",
                &["fabric-api"],
                "0.29.3+1.16",
                ModSource::Curseforge {
                    project_id: 306612,
                    file_id: 3159126,
                },
                Compatibility::Compatible,
            ),
            file(
                "mods/sodium.jar",
                &["sodium"],
                "0.1.0",
                ModSource::Unknown,
                Compatibility::Compatible,
            ),
        ];
        let groups = find_duplicates(&files);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].keep, "mods/fabric-api-0.29.3.jar");
        assert!(groups[0].can_remove);
    }

    #[test]
    fn similar_names_alone_are_not_duplicates() {
        let files = vec![
            file(
                "mods/jei-1.jar",
                &["jei"],
                "1",
                ModSource::Unknown,
                Compatibility::Compatible,
            ),
            file(
                "mods/jei-addon.jar",
                &["jeiaddon"],
                "1",
                ModSource::Unknown,
                Compatibility::Compatible,
            ),
        ];
        assert!(find_duplicates(&files).is_empty());
    }

    #[test]
    fn the_same_project_is_a_duplicate_even_without_metadata() {
        let source = ModSource::Modrinth {
            project_id: "P7dR8mSH".to_string(),
            version_id: "a".to_string(),
        };
        let files = vec![
            file("mods/a.jar", &[], "1", source, Compatibility::Compatible),
            file(
                "mods/b.jar",
                &[],
                "2",
                ModSource::Modrinth {
                    project_id: "P7dR8mSH".to_string(),
                    version_id: "b".to_string(),
                },
                Compatibility::Compatible,
            ),
        ];
        assert_eq!(find_duplicates(&files).len(), 1);
    }

    #[test]
    fn nothing_is_removed_when_no_copy_is_known_to_work() {
        let files = vec![
            file(
                "mods/a-1.jar",
                &["a"],
                "1",
                ModSource::Unknown,
                Compatibility::Unknown,
            ),
            file(
                "mods/a-2.jar",
                &["a"],
                "2",
                ModSource::Unknown,
                Compatibility::Incompatible,
            ),
        ];
        let groups = find_duplicates(&files);
        assert_eq!(groups[0].keep, "mods/a-1.jar");
        assert!(!groups[0].can_remove);
    }

    #[test]
    fn disabled_copies_are_not_duplicates() {
        let mut disabled = file(
            "mods/a-1.jar",
            &["a"],
            "1",
            ModSource::Unknown,
            Compatibility::Compatible,
        );
        disabled.enabled = false;
        let files = vec![
            disabled,
            file(
                "mods/a-2.jar",
                &["a"],
                "2",
                ModSource::Unknown,
                Compatibility::Compatible,
            ),
        ];
        assert!(find_duplicates(&files).is_empty());
    }

    #[test]
    fn curseforge_matches_need_the_jar_to_agree_on_the_loader() {
        let fabric = JarMetadata {
            loaders: vec![JarLoader::Fabric],
            mod_ids: vec!["a".to_string()],
            ..JarMetadata::default()
        };
        assert!(confident_curseforge_match(
            Some(&fabric),
            &["1.20.1".to_string(), "Fabric".to_string()]
        ));
        assert!(!confident_curseforge_match(
            Some(&fabric),
            &["1.20.1".to_string(), "Forge".to_string()]
        ));
        assert!(confident_curseforge_match(
            Some(&fabric),
            &["1.12.2".to_string()]
        ));
        assert!(!confident_curseforge_match(None, &["Fabric".to_string()]));
    }

    #[test]
    fn each_loader_reads_its_own_requirements() {
        let mut archive = jar(&[
            (
                "fabric.mod.json",
                r#"{ "id": "both", "depends": { "fabric-api": "*" } }"#,
            ),
            (
                "quilt.mod.json",
                r#"{ "quilt_loader": { "id": "both", "depends": [
                    "qsl", { "id": "extras", "optional": true } ] } }"#,
            ),
        ]);
        let metadata = metadata_from_archive(&mut archive, 0);
        assert_eq!(metadata.requirements(ModLoader::Fabric), ["fabric-api"]);
        assert_eq!(metadata.requirements(ModLoader::Quilt), ["qsl"]);
        assert!(metadata.requirements(ModLoader::Vanilla).is_empty());
    }

    fn hit(slug: &str, title: &str) -> SearchHit {
        SearchHit {
            project_id: slug.to_string(),
            slug: slug.to_string(),
            title: title.to_string(),
            icon_url: None,
        }
    }

    #[test]
    fn a_missing_mod_is_matched_by_name_not_by_any_result() {
        let found = best_match(
            "cloth_config",
            vec![
                hit("modmenu", "Mod Menu"),
                hit("cloth-config", "Cloth Config API"),
            ],
        );
        assert_eq!(found.map(|hit| hit.slug).as_deref(), Some("cloth-config"));
        let found = best_match(
            "architectury",
            vec![hit("architectury-api", "Architectury API")],
        );
        assert_eq!(
            found.map(|hit| hit.slug).as_deref(),
            Some("architectury-api")
        );
        assert!(
            best_match("flywheel", vec![hit("create", "Create")]).is_none()
        );
        assert!(
            best_match(
                "ftbquests",
                vec![hit(
                    "ftb-quests-precision-localizer",
                    "FTB Quests Precision Localizer"
                )]
            )
            .is_none()
        );
    }
}
