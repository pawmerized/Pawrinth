use crate::api::Result;
use theseus::plus::curseforge::{
    self, Category, DataMode, GameVersion, InstallOptions, InstallPlan,
    InstallReport, Project, ProjectFile, SearchQuery, SearchResults,
    UpdateSelection,
};
use theseus::plus::curseforge_export::{self, ExportReport};
use theseus::plus::curseforge_key::{self, KeyOutcome, KeyStatus};
use theseus::plus::curseforge_pack::{self, PackInfo, PreparedPack};
use theseus::plus::diagnostics::{self, CrashDiagnosis};
use theseus::plus::discord::{
    self, DiscordCheck, DiscordPreview, DiscordStatus,
};
use theseus::plus::horizon::{self, HorizonStatus};
use theseus::plus::manifest::{
    ManifestComparison, VersionedManifest, compare_manifests,
};
use theseus::plus::memory::{self, MemoryStatus};
use theseus::plus::mod_matching::{self, ModReport, SwitchReport};
use theseus::plus::mod_search;
use theseus::plus::news::{self, NewsFeed};
use theseus::plus::operations::{
    self, Operation, RestorePreviewItem, RestoreReport, StorageUsage,
    SyncReport, UpdatePreflight,
};
use theseus::plus::performance_mods;
use theseus::plus::server_console;
use theseus::plus::settings::{self, PlusSettings};
use theseus::plus::skin_gallery::{
    self, GalleryKeyOutcome, GalleryKeyStatus, GalleryPage, GallerySkinDetails,
};
use theseus::plus::skin_lookup::{self, SkinLookup};
use theseus::plus::storage;
use theseus::plus::technic::{self, PackDetails, PackPage};
use theseus::plus::theme_files;
use theseus::plus::version_check;
use theseus::plus::world_backups::{
    self, InstanceBackups, RestoreReport as WorldRestoreReport, WorldBackup,
};
use theseus::plus::zip_import;

pub fn init<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("plus")
        .invoke_handler(tauri::generate_handler![
            plus_settings_get,
            plus_settings_patch,
            plus_operations_list,
            plus_operation_preview,
            plus_operation_restore,
            plus_operation_delete,
            plus_storage_usage,
            plus_update_preflight,
            plus_snapshot_create,
            plus_manifest_compare,
            plus_sync_from_instance,
            plus_diagnose_log,
            plus_detect_minecraft_folder,
            plus_background_import,
            plus_theme_file_read,
            plus_theme_file_save,
            plus_news_feed,
            plus_discord_status,
            plus_discord_preview,
            plus_discord_refresh,
            plus_discord_check,
            plus_skin_lookup,
            plus_skin_file_save,
            plus_skin_gallery,
            plus_skin_gallery_details,
            plus_mineskin_key_status,
            plus_mineskin_key_save,
            plus_mineskin_key_remove,
            plus_cf_data_mode,
            plus_cf_key_status,
            plus_cf_key_save,
            plus_cf_key_test,
            plus_cf_key_remove,
            plus_cf_game_versions,
            plus_cf_search,
            plus_cf_classes,
            plus_cf_categories,
            plus_cf_project,
            plus_cf_description,
            plus_cf_files,
            plus_cf_all_files,
            plus_cf_changelog,
            plus_cf_install_options,
            plus_cf_plan_install,
            plus_cf_install,
            plus_cf_find_download,
            plus_cf_install_downloaded,
            plus_cf_installed,
            plus_cf_apply_updates,
            plus_cf_pack_prepare,
            plus_cf_pack_install,
            plus_cf_pack_prepare_file,
            plus_zip_inspect,
            plus_zip_import_instance,
            plus_cf_pack_list,
            plus_cf_export,
            plus_cf_installed_in,
            plus_cf_installed_projects,
            plus_cf_installed_file,
            plus_technic_browse,
            plus_technic_pack,
            plus_technic_prepare,
            plus_technic_install,
            plus_technic_installed,
            plus_pack_updates,
            plus_installed_identity,
            plus_modrinth_settings_preview,
            plus_mod_library_install,
            plus_server_pack_create,
            plus_copy_content_plan,
            plus_copy_content,
            plus_horizon_packs,
            plus_horizon_pack_install,
            plus_modrinth_settings_import,
            plus_memory_status,
            plus_memory_set_manual,
            plus_memory_use_automatic,
            plus_ftb_app_instances,
            plus_mods_check,
            plus_mods_remove_duplicate,
            plus_mods_switch_to_modrinth,
            plus_world_backups_list,
            plus_world_backups_set_schedule,
            plus_world_backup_now,
            plus_world_backup_restore,
            plus_world_backup_delete,
            plus_horizon_status,
            plus_horizon_set_up,
            plus_horizon_set_enabled,
            plus_horizon_remove,
            plus_storage_report,
            plus_storage_clean,
            plus_world_backups_folder,
            plus_world_backups_move,
            plus_performance_mods_add,
            plus_mods_missing,
            plus_mods_install,
            plus_mod_search_current,
            plus_mod_search_start,
            plus_mod_search_answer,
            plus_mod_search_stop,
            plus_version_check,
            plus_technic_builds,
            plus_server_console_status,
            plus_server_console_accept_eula,
            plus_server_console_start,
            plus_server_console_send,
            plus_server_console_force_stop,
        ])
        .build()
}

#[tauri::command]
pub async fn plus_settings_get() -> Result<PlusSettings> {
    Ok(settings::get().await?)
}

#[tauri::command]
pub async fn plus_settings_patch(
    patch: serde_json::Value,
) -> Result<PlusSettings> {
    Ok(settings::patch(patch).await?)
}

#[tauri::command]
pub async fn plus_operations_list(
    instance_id: String,
) -> Result<Vec<Operation>> {
    Ok(operations::list_operations(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_operation_preview(
    operation_id: String,
) -> Result<Vec<RestorePreviewItem>> {
    Ok(operations::preview_restore(&operation_id).await?)
}

#[tauri::command]
pub async fn plus_operation_restore(
    operation_id: String,
    ordinals: Vec<i64>,
    overwrite_conflicts: Vec<i64>,
) -> Result<RestoreReport> {
    Ok(
        operations::restore(&operation_id, &ordinals, &overwrite_conflicts)
            .await?,
    )
}

#[tauri::command]
pub async fn plus_operation_delete(operation_id: String) -> Result<()> {
    Ok(operations::delete_operation(&operation_id).await?)
}

#[tauri::command]
pub async fn plus_storage_usage() -> Result<StorageUsage> {
    Ok(operations::storage_usage().await?)
}

#[tauri::command]
pub async fn plus_update_preflight(
    instance_id: String,
) -> Result<UpdatePreflight> {
    Ok(operations::preflight_update(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_snapshot_create(
    instance_id: String,
    label: String,
) -> Result<String> {
    Ok(operations::create_snapshot(&instance_id, &label).await?)
}

/// Each side is an instance id, or a snapshot's operation id.
#[tauri::command]
pub async fn plus_manifest_compare(
    left: String,
    right: String,
) -> Result<(VersionedManifest, VersionedManifest, ManifestComparison)> {
    async fn read(id: &str) -> theseus::Result<VersionedManifest> {
        if id.starts_with("local:") {
            operations::instance_manifest(id).await
        } else {
            operations::snapshot_manifest(id).await
        }
    }
    let left = read(&left).await?;
    let right = read(&right).await?;
    let comparison = compare_manifests(&left.entries, &right.entries);
    Ok((left, right, comparison))
}

#[tauri::command]
pub async fn plus_sync_from_instance(
    source_id: String,
    target_id: String,
    paths: Vec<String>,
) -> Result<SyncReport> {
    Ok(operations::sync_from_instance(&source_id, &target_id, &paths).await?)
}

#[tauri::command]
pub async fn plus_diagnose_log(
    instance_id: String,
    log: String,
) -> Result<CrashDiagnosis> {
    Ok(diagnostics::diagnose_instance_log(&instance_id, &log).await?)
}

#[tauri::command]
pub async fn plus_cf_data_mode() -> Result<DataMode> {
    Ok(curseforge::data_mode().await)
}

#[tauri::command]
pub async fn plus_cf_key_status() -> Result<KeyStatus> {
    Ok(curseforge_key::status().await)
}

#[tauri::command]
pub async fn plus_cf_key_save(key: String) -> Result<KeyOutcome> {
    Ok(curseforge_key::save(&key).await?)
}

#[tauri::command]
pub async fn plus_cf_key_test(key: Option<String>) -> Result<KeyOutcome> {
    Ok(curseforge_key::test(key.as_deref()).await?)
}

#[tauri::command]
pub async fn plus_cf_key_remove() -> Result<()> {
    Ok(curseforge_key::remove().await?)
}

#[tauri::command]
pub async fn plus_cf_game_versions() -> Result<Vec<GameVersion>> {
    Ok(curseforge::game_versions().await?)
}

#[tauri::command]
pub async fn plus_cf_search(query: SearchQuery) -> Result<SearchResults> {
    Ok(curseforge::search(query).await?)
}

#[tauri::command]
pub async fn plus_cf_classes() -> Result<Vec<Category>> {
    Ok(curseforge::classes().await?)
}

#[tauri::command]
pub async fn plus_cf_categories(class_id: u32) -> Result<Vec<Category>> {
    Ok(curseforge::categories(class_id).await?)
}

#[tauri::command]
pub async fn plus_cf_project(id: u64) -> Result<Project> {
    Ok(curseforge::project(id).await?)
}

#[tauri::command]
pub async fn plus_cf_description(id: u64) -> Result<String> {
    Ok(curseforge::description(id).await?)
}

#[tauri::command]
pub async fn plus_cf_files(
    project_id: u64,
    game_version: Option<String>,
    loader_type: Option<u32>,
) -> Result<Vec<ProjectFile>> {
    Ok(curseforge::files(project_id, game_version, loader_type).await?)
}

#[tauri::command]
pub async fn plus_cf_all_files(
    project_id: u64,
    game_version: Option<String>,
    loader_type: Option<u32>,
) -> Result<Vec<ProjectFile>> {
    Ok(curseforge::all_files(project_id, game_version, loader_type).await?)
}

#[tauri::command]
pub async fn plus_cf_changelog(
    project_id: u64,
    file_id: u64,
) -> Result<String> {
    Ok(curseforge::changelog(project_id, file_id).await?)
}

#[tauri::command]
pub async fn plus_cf_install_options(
    instance_id: String,
    project_id: u64,
    include_incompatible: bool,
    loader_override: Option<String>,
) -> Result<InstallOptions> {
    Ok(curseforge::install_options(
        &instance_id,
        project_id,
        include_incompatible,
        loader_override.as_deref(),
    )
    .await?)
}

#[tauri::command]
pub async fn plus_cf_plan_install(
    instance_id: String,
    project_id: u64,
    file_id: u64,
    loader_override: Option<String>,
) -> Result<InstallPlan> {
    Ok(curseforge::plan_install(
        &instance_id,
        project_id,
        file_id,
        loader_override.as_deref(),
    )
    .await?)
}

#[tauri::command]
pub async fn plus_cf_install(
    instance_id: String,
    project_id: u64,
    file_id: u64,
    allow_incompatible: bool,
    skip_unavailable: bool,
    loader_override: Option<String>,
) -> Result<InstallReport> {
    Ok(curseforge::install(
        &instance_id,
        project_id,
        file_id,
        allow_incompatible,
        skip_unavailable,
        loader_override.as_deref(),
    )
    .await?)
}

#[tauri::command]
pub async fn plus_cf_installed(
    instance_id: String,
) -> Result<Vec<curseforge::InstalledFile>> {
    Ok(curseforge::installed_files(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_cf_find_download(
    file_name: String,
    file_length: u64,
) -> Result<Option<std::path::PathBuf>> {
    Ok(curseforge::find_download(&file_name, file_length).await?)
}

#[tauri::command]
pub async fn plus_cf_install_downloaded(
    instance_id: String,
    project_id: u64,
    file_id: u64,
    path: std::path::PathBuf,
    replace_path: Option<String>,
) -> Result<()> {
    Ok(curseforge::install_downloaded(
        &instance_id,
        project_id,
        file_id,
        &path,
        replace_path.as_deref(),
    )
    .await?)
}

#[tauri::command]
pub async fn plus_cf_apply_updates(
    instance_id: String,
    selections: Vec<UpdateSelection>,
) -> Result<String> {
    Ok(curseforge::apply_updates(&instance_id, selections).await?)
}

#[tauri::command]
pub async fn plus_cf_pack_prepare(
    project_id: u64,
    file_id: Option<u64>,
    instance_id: Option<String>,
) -> Result<PreparedPack> {
    Ok(curseforge_pack::prepare(project_id, file_id, instance_id).await?)
}

#[tauri::command]
pub async fn plus_cf_pack_install(
    token: String,
    instance_id: Option<String>,
) -> Result<theseus::install::InstallJobSnapshot> {
    Ok(curseforge_pack::install(&token, instance_id).await?)
}

#[tauri::command]
pub async fn plus_cf_pack_prepare_file(
    path: std::path::PathBuf,
) -> Result<PreparedPack> {
    Ok(curseforge_pack::prepare_file(path).await?)
}

#[tauri::command]
pub async fn plus_zip_inspect(
    path: std::path::PathBuf,
) -> Result<zip_import::ZipContents> {
    Ok(zip_import::inspect(path).await?)
}

#[tauri::command]
pub async fn plus_zip_import_instance(
    path: std::path::PathBuf,
) -> Result<theseus::install::InstallJobSnapshot> {
    Ok(zip_import::import_instance(path).await?)
}

#[tauri::command]
pub async fn plus_cf_installed_in(project_id: u64) -> Result<Vec<String>> {
    Ok(curseforge::installed_in(project_id).await?)
}

#[tauri::command]
pub async fn plus_cf_installed_projects(
    instance_id: String,
) -> Result<Vec<u64>> {
    Ok(curseforge::installed_projects(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_cf_installed_file(
    instance_id: String,
    project_id: u64,
) -> Result<Option<curseforge::InstalledOrigin>> {
    Ok(curseforge::installed_origin(&instance_id, project_id).await?)
}

#[tauri::command]
pub async fn plus_cf_export(
    instance_id: String,
    export_path: std::path::PathBuf,
    included_paths: Vec<String>,
    excluded_paths: Vec<String>,
    version: Option<String>,
    name: Option<String>,
) -> Result<ExportReport> {
    Ok(curseforge_export::export(
        &instance_id,
        export_path,
        included_paths,
        excluded_paths,
        version,
        name,
    )
    .await?)
}

#[tauri::command]
pub async fn plus_cf_pack_list() -> Result<Vec<PackInfo>> {
    Ok(curseforge_pack::installed_packs().await?)
}

#[tauri::command]
pub async fn plus_technic_browse(
    query: Option<String>,
    offset: usize,
    limit: usize,
    sort: Option<String>,
) -> Result<PackPage> {
    Ok(technic::browse(query, offset, limit, sort).await?)
}

#[tauri::command]
pub async fn plus_technic_pack(slug: String) -> Result<PackDetails> {
    Ok(technic::pack(slug).await?)
}

#[tauri::command]
pub async fn plus_technic_prepare(
    slug: String,
    allow_insecure: bool,
    instance_id: Option<String>,
    build: Option<String>,
) -> Result<technic::PreparedPack> {
    Ok(technic::prepare(slug, allow_insecure, instance_id, build).await?)
}

/// The builds a Technic pack's Solder server lists, or nothing for a one-download pack.
#[tauri::command]
pub async fn plus_technic_builds(
    slug: String,
) -> Result<Option<technic::PackBuilds>> {
    Ok(technic::builds(slug).await?)
}

#[tauri::command]
pub async fn plus_technic_install(
    token: String,
    instance_id: Option<String>,
) -> Result<theseus::install::InstallJobSnapshot> {
    Ok(technic::install(token, instance_id).await?)
}

#[tauri::command]
pub async fn plus_technic_installed() -> Result<Vec<technic::InstalledInfo>> {
    Ok(technic::installed_packs().await?)
}

/// Horizon's resource packs or shader packs that run on an instance.
#[tauri::command]
pub async fn plus_horizon_packs(
    instance_id: String,
    kind: theseus::plus::horizon_content::PackKind,
) -> Result<Vec<theseus::plus::horizon_content::HorizonPack>> {
    Ok(theseus::plus::horizon_content::list(&instance_id, kind).await?)
}

/// Installs a Horizon pack, replacing an older version of it.
#[tauri::command]
pub async fn plus_horizon_pack_install(
    instance_id: String,
    kind: theseus::plus::horizon_content::PackKind,
    id: String,
) -> Result<String> {
    Ok(
        theseus::plus::horizon_content::install(&instance_id, kind, &id)
            .await?,
    )
}

/// What copying content to another instance would do, without doing it.
#[tauri::command]
pub async fn plus_copy_content_plan(
    source_id: String,
    target_id: String,
    paths: Vec<String>,
) -> Result<Vec<theseus::plus::copy_content::CopyItem>> {
    Ok(
        theseus::plus::copy_content::plan(&source_id, &target_id, paths)
            .await?,
    )
}

/// Copies content to another instance as planned.
#[tauri::command]
pub async fn plus_copy_content(
    source_id: String,
    target_id: String,
    paths: Vec<String>,
) -> Result<theseus::plus::copy_content::CopyReport> {
    Ok(
        theseus::plus::copy_content::copy(&source_id, &target_id, paths)
            .await?,
    )
}

/// Makes a server folder for an instance inside the chosen folder.
#[tauri::command]
pub async fn plus_server_pack_create(
    instance_id: String,
    parent: std::path::PathBuf,
) -> Result<theseus::plus::server_pack::ServerPackReport> {
    Ok(theseus::plus::server_pack::create(&instance_id, parent).await?)
}

/// Installs the mod library's mods that fit a new instance.
#[tauri::command]
pub async fn plus_mod_library_install(
    instance_id: String,
) -> Result<theseus::plus::mod_library::LibraryReport> {
    Ok(theseus::plus::mod_library::install_into(&instance_id).await?)
}

/// What importing the official Modrinth App's settings would change.
#[tauri::command]
pub async fn plus_modrinth_settings_preview()
-> Result<theseus::plus::modrinth_app_settings::SettingsPreview> {
    Ok(theseus::plus::modrinth_app_settings::preview().await?)
}

/// Brings over the chosen settings from the official Modrinth App.
#[tauri::command]
pub async fn plus_modrinth_settings_import(keys: Vec<String>) -> Result<usize> {
    Ok(theseus::plus::modrinth_app_settings::apply(keys).await?)
}

/// What an instance has installed, by CurseForge project and by name, so either
/// site's pages can tell a mod is already there.
#[tauri::command]
pub async fn plus_installed_identity(
    instance_id: String,
) -> Result<theseus::plus::installed_identity::InstalledIdentity> {
    let state = theseus::State::get().await?;
    Ok(
        theseus::plus::installed_identity::of_instance(&instance_id, &state)
            .await?,
    )
}

/// Instances whose modpack has a newer version on Modrinth, CurseForge or Technic.
#[tauri::command]
pub async fn plus_pack_updates(
    force: bool,
) -> Result<Vec<theseus::plus::pack_updates::PackUpdate>> {
    Ok(theseus::plus::pack_updates::check(force).await?)
}

/// FTB App instances in a folder, with their own names, since their folders are
/// named by id.
#[tauri::command]
pub async fn plus_ftb_app_instances(
    path: std::path::PathBuf,
) -> Result<Vec<theseus::pack::import::ftb_app::FtbAppInstance>> {
    Ok(theseus::pack::import::ftb_app::list_instances(&path).await?)
}

/// Links unknown mods to CurseForge and lists duplicates and Modrinth equivalents.
#[tauri::command]
pub async fn plus_mods_check(instance_id: String) -> Result<ModReport> {
    Ok(mod_matching::check(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_mods_remove_duplicate(
    instance_id: String,
    remove_path: String,
    keep_path: String,
) -> Result<String> {
    Ok(
        mod_matching::remove_duplicate(&instance_id, &remove_path, &keep_path)
            .await?,
    )
}

#[tauri::command]
pub async fn plus_mods_switch_to_modrinth(
    instance_id: String,
    relative_path: String,
    version_id: String,
) -> Result<SwitchReport> {
    Ok(mod_matching::switch_to_modrinth(
        &instance_id,
        &relative_path,
        &version_id,
    )
    .await?)
}

#[tauri::command]
pub async fn plus_world_backups_list(
    instance_id: String,
) -> Result<InstanceBackups> {
    Ok(world_backups::list(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_world_backups_set_schedule(
    instance_id: String,
    schedule: settings::WorldBackupSchedule,
) -> Result<settings::WorldBackupSchedule> {
    Ok(world_backups::set_schedule(&instance_id, schedule).await?)
}

#[tauri::command]
pub async fn plus_world_backup_now(
    instance_id: String,
    world: String,
) -> Result<WorldBackup> {
    Ok(world_backups::back_up_now(&instance_id, &world).await?)
}

/// Replaces a world with one of its backups, after backing up the world as it is.
#[tauri::command]
pub async fn plus_world_backup_restore(
    instance_id: String,
    world: String,
    file_name: String,
) -> Result<WorldRestoreReport> {
    Ok(world_backups::restore(&instance_id, &world, &file_name).await?)
}

#[tauri::command]
pub async fn plus_world_backup_delete(
    instance_id: String,
    world: String,
    file_name: String,
) -> Result<()> {
    Ok(world_backups::delete(&instance_id, &world, &file_name).await?)
}

#[tauri::command]
pub async fn plus_world_backups_folder() -> Result<std::path::PathBuf> {
    Ok(world_backups::folder().await?)
}

/// Moves every world backup to `folder`, or back to Pawrinth's data folder for `None`.
#[tauri::command]
pub async fn plus_world_backups_move(
    folder: Option<std::path::PathBuf>,
) -> Result<std::path::PathBuf> {
    Ok(world_backups::move_to(folder).await?)
}

/// Adds well-known performance mods for each job the instance doesn't have covered.
#[tauri::command]
pub async fn plus_performance_mods_add(
    instance_id: String,
) -> Result<Vec<performance_mods::JobResult>> {
    Ok(performance_mods::add(&instance_id).await?)
}

/// Mods that turned-on mods need and the instance doesn't have.
#[tauri::command]
pub async fn plus_mods_missing(
    instance_id: String,
) -> Result<Vec<mod_matching::MissingRequirement>> {
    Ok(mod_matching::missing_requirements(&instance_id).await?)
}

/// Installs mods someone picked from Modrinth or CurseForge.
#[tauri::command]
pub async fn plus_mods_install(
    instance_id: String,
    mods: Vec<theseus::plus::mod_library::LibraryMod>,
) -> Result<theseus::plus::mod_library::LibraryReport> {
    Ok(theseus::plus::mod_library::install_picked(&instance_id, mods).await?)
}

#[tauri::command]
pub async fn plus_mod_search_current(
    instance_id: String,
) -> Result<Option<mod_search::SearchStatus>> {
    Ok(mod_search::current(&instance_id).await?)
}

/// Starts looking for the mod that makes an instance crash, with every mod off.
#[tauri::command]
pub async fn plus_mod_search_start(
    instance_id: String,
) -> Result<mod_search::SearchStatus> {
    Ok(mod_search::start(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_mod_search_answer(
    instance_id: String,
    crashed: bool,
) -> Result<mod_search::SearchStatus> {
    Ok(mod_search::answer(&instance_id, crashed).await?)
}

#[tauri::command]
pub async fn plus_mod_search_stop(instance_id: String) -> Result<()> {
    Ok(mod_search::stop(&instance_id).await?)
}

/// Which of an instance's turned-on mods have a release for another Minecraft version.
#[tauri::command]
pub async fn plus_version_check(
    instance_id: String,
    game_version: String,
) -> Result<version_check::VersionCheck> {
    Ok(version_check::check(&instance_id, &game_version).await?)
}

#[tauri::command]
pub async fn plus_server_console_status(
    instance_id: String,
    since: u64,
) -> Result<server_console::ConsoleStatus> {
    Ok(server_console::status(&instance_id, since).await?)
}

/// Writes `eula=true` in the instance's server pack, after someone clicked I agree.
#[tauri::command]
pub async fn plus_server_console_accept_eula(
    instance_id: String,
) -> Result<()> {
    Ok(server_console::accept_eula(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_server_console_start(instance_id: String) -> Result<()> {
    Ok(server_console::start(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_server_console_send(
    instance_id: String,
    line: String,
) -> Result<()> {
    Ok(server_console::send(&instance_id, &line).await?)
}

#[tauri::command]
pub fn plus_server_console_force_stop(instance_id: String) {
    server_console::force_stop(&instance_id);
}

#[tauri::command]
pub async fn plus_storage_report() -> Result<storage::StorageReport> {
    Ok(storage::report().await?)
}

#[tauri::command]
pub async fn plus_storage_clean(cleanup: storage::Cleanup) -> Result<u64> {
    Ok(storage::clean(cleanup).await?)
}

#[tauri::command]
pub async fn plus_memory_status(instance_id: String) -> Result<MemoryStatus> {
    Ok(memory::status(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_memory_set_manual(instance_id: String) -> Result<()> {
    Ok(memory::set_manual(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_memory_use_automatic(
    instance_id: String,
) -> Result<MemoryStatus> {
    Ok(memory::use_automatic(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_background_import(
    path: std::path::PathBuf,
) -> Result<std::path::PathBuf> {
    Ok(theseus::plus::backgrounds::import(&path).await?)
}

#[tauri::command]
pub async fn plus_theme_file_read(path: std::path::PathBuf) -> Result<String> {
    Ok(theme_files::read(&path).await?)
}

#[tauri::command]
pub async fn plus_theme_file_save(
    path: std::path::PathBuf,
    contents: String,
) -> Result<()> {
    Ok(theme_files::save(&path, &contents).await?)
}

#[tauri::command]
pub async fn plus_news_feed() -> Result<NewsFeed> {
    Ok(news::feed().await?)
}

#[tauri::command]
pub async fn plus_discord_status() -> Result<DiscordStatus> {
    Ok(discord::status().await?)
}

#[tauri::command]
pub async fn plus_discord_preview() -> Result<DiscordPreview> {
    Ok(discord::preview().await?)
}

#[tauri::command]
pub async fn plus_discord_refresh() -> Result<()> {
    Ok(discord::refresh().await?)
}

#[tauri::command]
pub async fn plus_discord_check() -> Result<DiscordCheck> {
    Ok(discord::check().await?)
}

#[tauri::command]
pub async fn plus_skin_lookup(query: String) -> Result<SkinLookup> {
    Ok(skin_lookup::lookup(&query).await)
}

#[tauri::command]
pub async fn plus_skin_gallery(
    query: Option<String>,
    after: Option<String>,
) -> Result<GalleryPage> {
    Ok(skin_gallery::list(query.as_deref(), after.as_deref()).await)
}

#[tauri::command]
pub async fn plus_skin_gallery_details(
    id: String,
) -> Result<Option<GallerySkinDetails>> {
    Ok(skin_gallery::details(&id).await)
}

#[tauri::command]
pub async fn plus_mineskin_key_status() -> Result<GalleryKeyStatus> {
    Ok(skin_gallery::key_status().await)
}

#[tauri::command]
pub async fn plus_mineskin_key_save(key: String) -> Result<GalleryKeyOutcome> {
    Ok(skin_gallery::key_save(&key).await?)
}

#[tauri::command]
pub async fn plus_mineskin_key_remove() -> Result<()> {
    Ok(skin_gallery::key_remove().await?)
}

#[tauri::command]
pub async fn plus_skin_file_save(
    path: std::path::PathBuf,
    bytes: Vec<u8>,
) -> Result<()> {
    Ok(skin_lookup::save_png(&path, &bytes).await?)
}

#[tauri::command]
pub async fn plus_detect_minecraft_folder()
-> Result<Option<theseus::plus::setup::MinecraftFolder>> {
    Ok(theseus::plus::setup::detect_minecraft_folder().await)
}

#[tauri::command]
pub async fn plus_horizon_status(instance_id: String) -> Result<HorizonStatus> {
    Ok(horizon::status(&instance_id).await?)
}

/// Downloads or updates Horizon and prepares it from Minecraft 26.3.
#[tauri::command]
pub async fn plus_horizon_set_up(instance_id: String) -> Result<HorizonStatus> {
    Ok(horizon::set_up(&instance_id).await?)
}

#[tauri::command]
pub async fn plus_horizon_set_enabled(
    instance_id: String,
    enabled: bool,
) -> Result<()> {
    Ok(horizon::set_enabled(&instance_id, enabled).await?)
}

#[tauri::command]
pub async fn plus_horizon_remove() -> Result<()> {
    Ok(horizon::remove().await?)
}
