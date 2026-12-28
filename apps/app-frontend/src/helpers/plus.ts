import { invoke } from '@tauri-apps/api/core'

import type { InstallJobSnapshot } from '@/generated/app-events/InstallJobSnapshot'

export type Density = 'comfortable' | 'compact'

export interface PlusSettings {
	appearance: {
		active_theme_id: string | null
		themes: unknown[]
		background: unknown
		logo: string | null
		/** Read with `readCustomLogo`. */
		custom_logo: unknown
	}
	interface: {
		ui_scale: number
		reduce_motion: boolean
		density: Density
		remember_last_page: boolean
		classic_layout: boolean
	}
	rollback: {
		enabled: boolean
		max_operations_per_instance: number
		max_storage_bytes: number
		retention_days: number
		auto_cleanup: boolean
	}
	diagnostics: {
		send_logs_to_mclogs: boolean
	}
	onboarding: {
		wizard_completed: boolean
	}
	privacy: {
		streamer_mode: boolean
		blur_usernames: boolean
		display_name: string | null
	}
	discovery: {
		remember_search_history: boolean
		search_history: string[]
		recently_viewed: unknown[]
	}
	skins: {
		favorites: unknown[]
	}
	discord: {
		use_custom: boolean
		application_id: string | null
		show_instance: boolean
		show_version: boolean
		show_elapsed: boolean
		show_loader_badge: boolean
		idle_text: string | null
		idle_state_text: string | null
		playing_text: string | null
		playing_state_text: string | null
		logo_image: string | null
		logo_text: string | null
		button_label: string | null
		button_url: string | null
		second_button_label: string | null
		second_button_url: string | null
	}
	curseforge: {
		use_community_proxy: boolean
	}
	mod_library: {
		enabled: boolean
		mods: LibraryMod[]
	}
	/** Instances that play with Horizon, by id. */
	horizon: {
		instances: Record<string, boolean>
	}
}

/** A mod in the personal mod library, from either site. */
export interface LibraryMod {
	source: 'modrinth' | 'curseforge'
	project_id: string
	name: string
	slug: string | null
	icon_url: string | null
	/** Whether new instances get it. */
	auto_install: boolean
}

export type LibrarySkipReason =
	| 'already_installed'
	| 'no_matching_version'
	| 'curseforge_unavailable'
	| 'on_website'
	| 'failed'

export interface LibraryReport {
	installed: string[]
	skipped: { name: string; reason: LibrarySkipReason; detail: string | null }[]
}

export interface MissingRequirement {
	/** The missing mod's id, as the mods that need it write it. */
	id: string
	needed_by: string[]
	/** The Modrinth project that's almost surely it, with a version for the instance. */
	modrinth: { project_id: string; slug: string; name: string; icon_url: string | null } | null
	/** A turned-off mod in the instance that provides it, which is looked up instead. */
	turned_off: { path: string; name: string } | null
}

/** Mods that the instance's turned-on mods need and it doesn't have. */
export async function plus_mods_missing(instanceId: string): Promise<MissingRequirement[]> {
	return await invoke('plugin:plus|plus_mods_missing', { instanceId })
}

/** Installs mods someone picked, skipping any the instance already has. */
export async function plus_mods_install(
	instanceId: string,
	mods: LibraryMod[],
): Promise<LibraryReport> {
	return await invoke('plugin:plus|plus_mods_install', { instanceId, mods })
}

export interface ServerConsoleStatus {
	/** The server pack Pawrinth last made for the instance, if it's still there. */
	folder: string | null
	running: boolean
	needs_eula: boolean
	/** The lines from number `since` on. */
	lines: string[]
	/** The number to ask from next time. */
	next: number
}

export async function plus_server_console_status(
	instanceId: string,
	since: number,
): Promise<ServerConsoleStatus> {
	return await invoke('plugin:plus|plus_server_console_status', { instanceId, since })
}

/** Writes `eula=true` in the instance's server pack. Only call it after someone clicked I agree. */
export async function plus_server_console_accept_eula(instanceId: string): Promise<void> {
	await invoke('plugin:plus|plus_server_console_accept_eula', { instanceId })
}

export async function plus_server_console_start(instanceId: string): Promise<void> {
	await invoke('plugin:plus|plus_server_console_start', { instanceId })
}

/** Types a line into the server's console. `stop` stops the server. */
export async function plus_server_console_send(instanceId: string, line: string): Promise<void> {
	await invoke('plugin:plus|plus_server_console_send', { instanceId, line })
}

export async function plus_server_console_force_stop(instanceId: string): Promise<void> {
	await invoke('plugin:plus|plus_server_console_force_stop', { instanceId })
}

export type ModReadiness = 'ready' | 'not_yet' | 'unknown'

export interface VersionCheck {
	game_version: string
	mods: { name: string; readiness: ModReadiness }[]
}

/** Which of an instance's turned-on mods have a release for another Minecraft version. */
export async function plus_version_check(
	instanceId: string,
	gameVersion: string,
): Promise<VersionCheck> {
	return await invoke('plugin:plus|plus_version_check', { instanceId, gameVersion })
}

export type ModSearchFinding =
	| { kind: 'mod'; path: string; name: string | null; needs: string[] }
	| { kind: 'not_mods'; name: null; needs: string[] }
	| { kind: 'not_found'; name: null; needs: string[] }

export interface ModSearchStatus {
	/** 0 is the launch with every mod off. */
	step: number
	turned_on: number
	total: number
	suspects: number
	steps_left: number
	/** Set once the search has ended and every mod is back as it was. */
	finding: ModSearchFinding | null
}

export async function plus_mod_search_current(instanceId: string): Promise<ModSearchStatus | null> {
	return await invoke('plugin:plus|plus_mod_search_current', { instanceId })
}

/** Starts looking for the mod that makes an instance crash, with every mod off. */
export async function plus_mod_search_start(instanceId: string): Promise<ModSearchStatus> {
	return await invoke('plugin:plus|plus_mod_search_start', { instanceId })
}

export async function plus_mod_search_answer(
	instanceId: string,
	crashed: boolean,
): Promise<ModSearchStatus> {
	return await invoke('plugin:plus|plus_mod_search_answer', { instanceId, crashed })
}

/** Ends a search early, turning every mod that was on back on. */
export async function plus_mod_search_stop(instanceId: string): Promise<void> {
	await invoke('plugin:plus|plus_mod_search_stop', { instanceId })
}

export interface ServerPackReport {
	folder: string
	mods: number
	left_out: {
		file: string
		reason: 'declared_client' | 'modrinth_client_only' | 'curseforge_client_only'
	}[]
	java_version: number | null
}

export type CopyStatus =
	| 'same_version'
	| 'other_version'
	| 'copy_file'
	| 'already_installed'
	| 'no_version'
	| 'curseforge_unavailable'
	| 'older_game'
	| 'game_running'

export interface CopyItem {
	path: string
	name: string
	status: CopyStatus
}

/** What copying content to another instance would do. Nothing changes. */
export async function plus_copy_content_plan(
	sourceId: string,
	targetId: string,
	paths: string[],
): Promise<CopyItem[]> {
	return await invoke('plugin:plus|plus_copy_content_plan', { sourceId, targetId, paths })
}

export async function plus_copy_content(
	sourceId: string,
	targetId: string,
	paths: string[],
): Promise<{ copied: string[]; failed: [string, string][] }> {
	return await invoke('plugin:plus|plus_copy_content', { sourceId, targetId, paths })
}

/** Makes a ready-to-run server folder for an instance inside `parent`. */
export async function plus_server_pack_create(
	instanceId: string,
	parent: string,
): Promise<ServerPackReport> {
	return await invoke('plugin:plus|plus_server_pack_create', { instanceId, parent })
}

/** Installs the mod library's mods that fit an instance. */
export async function plus_mod_library_install(instanceId: string): Promise<LibraryReport> {
	return await invoke('plugin:plus|plus_mod_library_install', { instanceId })
}

type DeepPartial<T> = {
	[K in keyof T]?: T[K] extends unknown[] ? T[K] : T[K] extends object ? DeepPartial<T[K]> : T[K]
}

export type PlusSettingsPatch = DeepPartial<PlusSettings>

export async function plus_settings_get(): Promise<PlusSettings> {
	return await invoke<PlusSettings>('plugin:plus|plus_settings_get')
}

export async function plus_settings_patch(patch: PlusSettingsPatch): Promise<PlusSettings> {
	return await invoke<PlusSettings>('plugin:plus|plus_settings_patch', { patch })
}

export type ItemChange = 'updated' | 'added' | 'removed' | 'toggled'
export type ContentProvider = 'modrinth' | 'local' | 'curseforge'

export interface ManifestEntry {
	file_id: string
	relative_path: string
	file_name: string
	enabled: boolean
	sha512: string
	size: number
	provider: ContentProvider
	project_id: string | null
	version_id: string | null
	project_type: string
	source_kind: string
}

export interface OperationItem {
	ordinal: number
	change: ItemChange
	before: ManifestEntry | null
	after: ManifestEntry | null
}

export type OperationKind = 'update_all' | 'update_one' | 'rollback' | 'snapshot'
export type OperationState =
	| 'applying'
	| 'applied'
	| 'partial'
	| 'reverted'
	| 'captured'
	| 'needs_attention'

export interface Operation {
	id: string
	instance_id: string
	kind: OperationKind
	state: OperationState
	parent_id: string | null
	label: string | null
	game_version: string
	loader: string
	loader_version: string | null
	last_error: string | null
	created_at: number
	finished_at: number | null
	items: OperationItem[]
}

export type RestoreStatus =
	| 'restorable'
	| 'already_restored'
	| 'changed_since'
	| 'removed_since'
	| 'path_occupied'
	| 'backup_damaged'

export interface RestorePreviewItem extends OperationItem {
	status: RestoreStatus
}

export interface RestoreReport {
	restored: string[]
	skipped: string[]
	rollback_operation_id: string | null
}

export interface StorageUsage {
	used_bytes: number
	limit_bytes: number
	operations: number
}

export interface UpdatePreflight {
	required_bytes: number
	available_bytes: number
	enough_space: boolean
	rollback_enabled: boolean
	over_budget: boolean
	usage: StorageUsage
}

export interface VersionedManifest {
	game_version: string
	loader: string
	loader_version: string | null
	entries: ManifestEntry[]
}

export interface VersionDifference {
	left: ManifestEntry
	right: ManifestEntry
}

export interface ManifestComparison {
	same: ManifestEntry[]
	only_left: ManifestEntry[]
	only_right: ManifestEntry[]
	different_versions: VersionDifference[]
	different_sources: VersionDifference[]
}

export interface SyncReport {
	copied: string[]
	skipped: string[]
}

export type FindingKind =
	| 'missing_dependency'
	| 'version_mismatch'
	| 'wrong_loader'
	| 'java_version'
	| 'out_of_memory'
	| 'mod_conflict'
	| 'mixin_failure'
	| 'corrupt_config'
	| 'java_argument'

export interface Finding {
	kind: FindingKind
	confidence: 'confirmed' | 'possible'
	evidence: string
	subject: string | null
	related_files: string[]
}

export async function plus_operations_list(instanceId: string): Promise<Operation[]> {
	return await invoke<Operation[]>('plugin:plus|plus_operations_list', { instanceId })
}

export async function plus_operation_preview(operationId: string): Promise<RestorePreviewItem[]> {
	return await invoke<RestorePreviewItem[]>('plugin:plus|plus_operation_preview', { operationId })
}

export async function plus_operation_restore(
	operationId: string,
	ordinals: number[],
	overwriteConflicts: number[],
): Promise<RestoreReport> {
	return await invoke<RestoreReport>('plugin:plus|plus_operation_restore', {
		operationId,
		ordinals,
		overwriteConflicts,
	})
}

export async function plus_operation_delete(operationId: string): Promise<void> {
	await invoke('plugin:plus|plus_operation_delete', { operationId })
}

export async function plus_storage_usage(): Promise<StorageUsage> {
	return await invoke<StorageUsage>('plugin:plus|plus_storage_usage')
}

export async function plus_update_preflight(instanceId: string): Promise<UpdatePreflight> {
	return await invoke<UpdatePreflight>('plugin:plus|plus_update_preflight', { instanceId })
}

export async function plus_snapshot_create(instanceId: string, label: string): Promise<string> {
	return await invoke<string>('plugin:plus|plus_snapshot_create', { instanceId, label })
}

export async function plus_manifest_compare(
	left: string,
	right: string,
): Promise<[VersionedManifest, VersionedManifest, ManifestComparison]> {
	return await invoke('plugin:plus|plus_manifest_compare', { left, right })
}

export async function plus_sync_from_instance(
	sourceId: string,
	targetId: string,
	paths: string[],
): Promise<SyncReport> {
	return await invoke<SyncReport>('plugin:plus|plus_sync_from_instance', {
		sourceId,
		targetId,
		paths,
	})
}

export async function plus_diagnose_log(
	instanceId: string,
	log: string,
): Promise<{ findings: Finding[] }> {
	return await invoke('plugin:plus|plus_diagnose_log', { instanceId, log })
}

export interface CfCategory {
	id: number
	name: string
	slug: string
	classId: number | null
	isClass: boolean | null
}

export interface CfAuthor {
	id?: number | null
	name: string
	url: string | null
	avatarUrl?: string | null
}

export interface CfImage {
	url: string | null
	thumbnailUrl: string | null
	title?: string | null
	description?: string | null
}

export interface CfProject {
	id: number
	name: string
	slug: string
	summary: string
	links: {
		websiteUrl: string | null
		sourceUrl: string | null
		wikiUrl?: string | null
		issuesUrl?: string | null
	}
	classId: number | null
	downloadCount: number
	logo: CfImage | null
	screenshots?: CfImage[]
	thumbsUpCount: number | null
	dateCreated?: string | null
	dateReleased: string | null
	latestFilesIndexes: { gameVersion: string; modLoader: number | null }[]
	latestFiles: { gameVersions: string[] }[]
	authors: CfAuthor[]
	categories: CfCategory[]
	dateModified: string | null
	allowModDistribution: boolean | null
}

export interface CfFile {
	id: number
	modId: number
	displayName: string
	fileName: string
	releaseType: number
	fileDate: string
	fileLength: number
	downloadCount?: number
	downloadUrl: string | null
	gameVersions: string[]
	dependencies: { modId: number; relationType: number }[]
}

export interface CfSearchQuery {
	classId?: number | null
	searchFilter?: string | null
	gameVersion?: string | null
	modLoaderType?: number | null
	categoryId?: number | null
	authorId?: number | null
	sortField?: number | null
	sortOrder?: 'asc' | 'desc' | null
	index: number
	pageSize: number
}

export interface CfSearchResults {
	data: CfProject[]
	pagination: { index: number; pageSize: number; resultCount: number; totalCount: number }
}

export type CfCompatibility =
	| { status: 'compatible' }
	| { status: 'unknown'; reason: string }
	| { status: 'incompatible'; reason: string }

export interface CfFileOption {
	file: CfFile
	compatibility: CfCompatibility
}

export interface CfInstallOptions {
	files: CfFileOption[]
	recommended_file_id: number | null
}

export interface CfPlannedDependency {
	project_id: number
	name: string
	website_url: string | null
	status: 'will_install' | 'already_installed' | 'on_website' | 'unavailable'
	file: CfFile | null
	reason: string | null
}

export interface CfInstallPlan {
	project: CfProject
	file: CfFile
	compatibility: CfCompatibility
	can_download: boolean
	/** Only CurseForge's website offers the file, so it's downloaded there first. */
	website_only: boolean
	required: CfPlannedDependency[]
	optional: CfPlannedDependency[]
	conflicts: string[]
}

export interface CfInstallReport {
	installed: string[]
	already_installed: string[]
	unavailable: string[]
}

export type CfDataMode = 'live' | 'sample' | 'needs_key' | 'key_rejected'

export async function plus_cf_data_mode(): Promise<CfDataMode> {
	return await invoke('plugin:plus|plus_cf_data_mode')
}

export type CfKeyCheck =
	| 'valid'
	| 'rejected'
	| 'rate_limited'
	| 'service_error'
	| 'unreachable'
	| 'malformed'
	| 'blocked'

export interface CfKeyStatus {
	/** `pawrinth` is the key built into Pawrinth, which nothing ever shows. */
	source: 'user' | 'pawrinth' | null
	/** Only the last few characters of the user's own key. No command ever returns a key. */
	hint: string | null
	check: CfKeyCheck | null
	store_available: boolean
}

export interface CfKeyOutcome {
	check: CfKeyCheck
	saved: boolean
	unusual_format: boolean
}

export async function plus_cf_key_status(): Promise<CfKeyStatus> {
	return await invoke('plugin:plus|plus_cf_key_status')
}

export async function plus_cf_key_save(key: string): Promise<CfKeyOutcome> {
	return await invoke('plugin:plus|plus_cf_key_save', { key })
}

/** Tests a key that hasn't been saved, or the saved one when given `null`. */
export async function plus_cf_key_test(key: string | null): Promise<CfKeyOutcome> {
	return await invoke('plugin:plus|plus_cf_key_test', { key })
}

export async function plus_cf_key_remove(): Promise<void> {
	await invoke('plugin:plus|plus_cf_key_remove')
}

export interface CfGameVersion {
	versionString: string
	gameVersionTypeId: number | null
	approved: boolean | null
}

export async function plus_cf_game_versions(): Promise<CfGameVersion[]> {
	return await invoke('plugin:plus|plus_cf_game_versions')
}

export async function plus_cf_search(query: CfSearchQuery): Promise<CfSearchResults> {
	return await invoke('plugin:plus|plus_cf_search', { query })
}

export async function plus_cf_classes(): Promise<CfCategory[]> {
	return await invoke('plugin:plus|plus_cf_classes')
}

export async function plus_cf_categories(classId: number): Promise<CfCategory[]> {
	return await invoke('plugin:plus|plus_cf_categories', { classId })
}

export async function plus_cf_project(id: number): Promise<CfProject> {
	return await invoke('plugin:plus|plus_cf_project', { id })
}

export async function plus_cf_description(id: number): Promise<string> {
	return await invoke('plugin:plus|plus_cf_description', { id })
}

export async function plus_cf_files(
	projectId: number,
	gameVersion: string | null,
	loaderType: number | null,
): Promise<CfFile[]> {
	return await invoke('plugin:plus|plus_cf_files', { projectId, gameVersion, loaderType })
}

/** Up to 500 of a project's files, newest first, for its Versions tab. */
export async function plus_cf_all_files(
	projectId: number,
	gameVersion: string | null,
	loaderType: number | null,
): Promise<CfFile[]> {
	return await invoke('plugin:plus|plus_cf_all_files', { projectId, gameVersion, loaderType })
}

export async function plus_cf_changelog(projectId: number, fileId: number): Promise<string> {
	return await invoke('plugin:plus|plus_cf_changelog', { projectId, fileId })
}

export async function plus_cf_install_options(
	instanceId: string,
	projectId: number,
	includeIncompatible: boolean,
	loaderOverride: string | null,
): Promise<CfInstallOptions> {
	return await invoke('plugin:plus|plus_cf_install_options', {
		instanceId,
		projectId,
		includeIncompatible,
		loaderOverride,
	})
}

export async function plus_cf_plan_install(
	instanceId: string,
	projectId: number,
	fileId: number,
	loaderOverride: string | null,
): Promise<CfInstallPlan> {
	return await invoke('plugin:plus|plus_cf_plan_install', {
		instanceId,
		projectId,
		fileId,
		loaderOverride,
	})
}

export async function plus_cf_install(
	instanceId: string,
	projectId: number,
	fileId: number,
	allowIncompatible: boolean,
	skipUnavailable: boolean,
	loaderOverride: string | null,
): Promise<CfInstallReport> {
	return await invoke('plugin:plus|plus_cf_install', {
		loaderOverride,
		instanceId,
		projectId,
		fileId,
		allowIncompatible,
		skipUnavailable,
	})
}

/** A file in the Downloads folder that may be this one; installing it checks that it is. */
export async function plus_cf_find_download(
	fileName: string,
	fileLength: number,
): Promise<string | null> {
	return await invoke('plugin:plus|plus_cf_find_download', { fileName, fileLength })
}

/**
 * Installs a copy downloaded from CurseForge's website once it's checked to be that file.
 * With `replacePath`, it switches that installed file to this one instead.
 */
export async function plus_cf_install_downloaded(
	instanceId: string,
	projectId: number,
	fileId: number,
	path: string,
	replacePath: string | null,
): Promise<void> {
	return await invoke('plugin:plus|plus_cf_install_downloaded', {
		instanceId,
		projectId,
		fileId,
		path,
		replacePath,
	})
}

export interface CfInstalledFile {
	relative_path: string
	project_id: number
	file_id: number
	project: CfProject | null
	current_file: CfFile | null
	update: CfFile | null
}

export async function plus_cf_installed(instanceId: string): Promise<CfInstalledFile[]> {
	return await invoke('plugin:plus|plus_cf_installed', { instanceId })
}

export async function plus_cf_apply_updates(
	instanceId: string,
	selections: { relative_path: string; project_id: number; file_id: number }[],
): Promise<string> {
	return await invoke('plugin:plus|plus_cf_apply_updates', { instanceId, selections })
}

export type CfMissingReason = 'not_distributable' | 'unavailable' | 'unsupported'

export interface CfMissingFile {
	project_id: number
	file_id: number
	name: string
	file_name: string | null
	/** 0 when it isn't known. */
	file_length: number
	download_page: string | null
	reason: CfMissingReason
}

export interface CfPreparedPack {
	token: string
	project_id: number
	file_id: number
	name: string
	version: string
	game_version: string
	loader: string
	loader_version: string | null
	file_count: number
	total_bytes: number
	missing: CfMissingFile[]
	optional_skipped: number
	kept: string[]
}

export interface CfPackInfo {
	instance_id: string
	/** 0 for a pack from a `.zip` that isn't known to be any CurseForge project. */
	project_id: number
	file_id: number
	name: string
	version: string
	missing: CfMissingFile[]
	kept: string[]
}

export async function plus_cf_pack_prepare(
	projectId: number,
	fileId: number | null,
	instanceId: string | null,
): Promise<CfPreparedPack> {
	return await invoke('plugin:plus|plus_cf_pack_prepare', { projectId, fileId, instanceId })
}

export interface ZipContents {
	kind: 'modrinth_pack' | 'curseforge_pack' | 'instance'
	/** Mods inside the file itself, which no site has checked. */
	bundled_mods: string[]
}

export async function plus_zip_inspect(path: string): Promise<ZipContents> {
	return await invoke('plugin:plus|plus_zip_inspect', { path })
}

export async function plus_zip_import_instance(path: string): Promise<InstallJobSnapshot> {
	return await invoke('plugin:plus|plus_zip_import_instance', { path })
}

export async function plus_cf_pack_prepare_file(path: string): Promise<CfPreparedPack> {
	return await invoke('plugin:plus|plus_cf_pack_prepare_file', { path })
}

export async function plus_cf_pack_install(
	token: string,
	instanceId: string | null,
): Promise<InstallJobSnapshot> {
	return await invoke('plugin:plus|plus_cf_pack_install', { token, instanceId })
}

export async function plus_cf_installed_in(projectId: number): Promise<string[]> {
	return await invoke('plugin:plus|plus_cf_installed_in', { projectId })
}

export async function plus_cf_installed_projects(instanceId: string): Promise<number[]> {
	return await invoke('plugin:plus|plus_cf_installed_projects', { instanceId })
}

/** What an instance has installed, by CurseForge project and by name, wherever it came from. */
export interface InstalledIdentity {
	curseforge_ids: number[]
	/** Lowercase letters and digits only. */
	names: string[]
}

export async function plus_installed_identity(instanceId: string): Promise<InstalledIdentity> {
	return await invoke('plugin:plus|plus_installed_identity', { instanceId })
}

export interface CfInstalledOrigin {
	relative_path: string
	file_id: number
}

export async function plus_cf_installed_file(
	instanceId: string,
	projectId: number,
): Promise<CfInstalledOrigin | null> {
	return await invoke('plugin:plus|plus_cf_installed_file', { instanceId, projectId })
}

export interface CfExportReport {
	listed: number
	matched: number
	included: string[]
	looked_up: boolean
}

export async function plus_cf_export(
	instanceId: string,
	exportPath: string,
	includedPaths: string[],
	excludedPaths: string[],
	version: string | null,
	name: string | null,
): Promise<CfExportReport> {
	return await invoke('plugin:plus|plus_cf_export', {
		instanceId,
		exportPath,
		includedPaths,
		excludedPaths,
		version,
		name,
	})
}

export async function plus_cf_pack_list(): Promise<CfPackInfo[]> {
	return await invoke('plugin:plus|plus_cf_pack_list')
}

export interface TechnicPackSummary {
	slug: string
	name: string
	author: string | null
	summary: string | null
	icon_url: string | null
	game_version: string | null
	installs: number | null
	ratings: number | null
	tags: string[]
}

export interface TechnicPackPage {
	packs: TechnicPackSummary[]
	total: number
}

export interface TechnicPackUpdate {
	author: string | null
	date: number | null
	text: string
}

export interface TechnicPackDetails {
	slug: string
	name: string
	author: string | null
	description: string | null
	icon_url: string | null
	background_url: string | null
	game_version: string | null
	version: string | null
	installs: number | null
	runs: number | null
	ratings: number | null
	official: boolean
	tags: string[]
	page_url: string | null
	updates: TechnicPackUpdate[]
	downloadable: boolean
	insecure: boolean
}

export interface TechnicPreparedPack {
	token: string
	slug: string
	name: string
	version: string
	game_version: string
	loader: string
	loader_version: string | null
	file_count: number
	total_bytes: number
	unverified: string[]
	/** For an update: files someone changed or added, which the update leaves alone. */
	kept: string[]
}

/** An instance installed from a Technic pack that Pawrinth can update. */
export interface TechnicInstalledPack {
	instance_id: string
	slug: string
	name: string
	version: string
}

export type PackProvider = 'modrinth' | 'curseforge' | 'technic'

/** A newer version of the modpack an instance was installed from. */
export interface PackUpdate {
	instance_id: string
	provider: PackProvider
	latest: string
	/** The newer version's id on Modrinth or CurseForge. Technic has none. */
	latest_id: string | null
}

/**
 * Technic's trending packs followed by the ones Pawrinth found, or the packs matching a
 * search. `sort` is `newest` or `name` to reorder the list shown without a search.
 */
export async function plus_technic_browse(
	query: string | null,
	offset: number,
	limit: number,
	sort: string | null = null,
): Promise<TechnicPackPage> {
	return await invoke('plugin:plus|plus_technic_browse', { query, offset, limit, sort })
}

export async function plus_technic_pack(slug: string): Promise<TechnicPackDetails> {
	return await invoke('plugin:plus|plus_technic_pack', { slug })
}

export interface TechnicPackBuilds {
	/** The one installed unless someone picks another. */
	recommended: string
	/** Last listed first, which is usually the newest. */
	builds: string[]
}

/** The builds a pack's Solder server lists, or null for a pack that is one download. */
export async function plus_technic_builds(slug: string): Promise<TechnicPackBuilds | null> {
	return await invoke('plugin:plus|plus_technic_builds', { slug })
}

/**
 * Downloads and converts a pack. Packs that download over plain HTTP need `allowInsecure`.
 * With an instance, it's prepared as an update of the pack that instance already has.
 * `build` picks one of a Solder pack's builds instead of the recommended one.
 */
export async function plus_technic_prepare(
	slug: string,
	allowInsecure: boolean,
	instanceId: string | null = null,
	build: string | null = null,
): Promise<TechnicPreparedPack> {
	return await invoke('plugin:plus|plus_technic_prepare', {
		slug,
		allowInsecure,
		instanceId,
		build,
	})
}

export async function plus_technic_install(
	token: string,
	instanceId: string | null = null,
): Promise<InstallJobSnapshot> {
	return await invoke('plugin:plus|plus_technic_install', { token, instanceId })
}

export async function plus_technic_installed(): Promise<TechnicInstalledPack[]> {
	return await invoke('plugin:plus|plus_technic_installed')
}

export interface SettingsImportChange {
	key: string
	current: unknown
	incoming: unknown
}

/** What importing the official Modrinth App's settings would change. */
export interface SettingsImportPreview {
	found: boolean
	changes: SettingsImportChange[]
	matching: number
}

export async function plus_modrinth_settings_preview(): Promise<SettingsImportPreview> {
	return await invoke('plugin:plus|plus_modrinth_settings_preview')
}

/** Brings over only the chosen settings. Resolves to how many changed. */
export async function plus_modrinth_settings_import(keys: string[]): Promise<number> {
	return await invoke('plugin:plus|plus_modrinth_settings_import', { keys })
}

/** Instances whose modpack has a newer version. `force` asks the sites again. */
export async function plus_pack_updates(force = false): Promise<PackUpdate[]> {
	return await invoke('plugin:plus|plus_pack_updates', { force })
}

export type PlusMemorySource = 'technic' | 'ftb_app'

export interface PlusMemoryStatus {
	recommended_mb: number | null
	source: PlusMemorySource | null
	automatic: boolean
	current_mb: number | null
	total_mb: number
	suggested_mb: number | null
	reduced: boolean
}

/** The pack's recommended memory, if it has one, and whether it's applied automatically. */
export async function plus_memory_status(instanceId: string): Promise<PlusMemoryStatus> {
	return await invoke('plugin:plus|plus_memory_status', { instanceId })
}

export async function plus_memory_set_manual(instanceId: string): Promise<void> {
	await invoke('plugin:plus|plus_memory_set_manual', { instanceId })
}

export async function plus_memory_use_automatic(instanceId: string): Promise<PlusMemoryStatus> {
	return await invoke('plugin:plus|plus_memory_use_automatic', { instanceId })
}

export interface FtbAppInstance {
	folder: string
	name: string
	pack_version: string | null
	game_version: string
	loader: string
}

/** FTB App instances in a folder, with the names the FTB App shows. */
export async function plus_ftb_app_instances(path: string): Promise<FtbAppInstance[]> {
	return await invoke('plugin:plus|plus_ftb_app_instances', { path })
}

export type CheckedModSource =
	| { provider: 'modrinth'; project_id: string; version_id: string }
	| { provider: 'curseforge'; project_id: number; file_id: number }
	| { provider: 'unknown' }

export type ModCompatibility = 'compatible' | 'incompatible' | 'unknown'

export interface CheckedModFile {
	relative_path: string
	file_name: string
	enabled: boolean
	source: CheckedModSource
	name: string
	version: string | null
	mod_ids: string[]
	compatibility: ModCompatibility
}

export interface DuplicateModGroup {
	name: string
	files: CheckedModFile[]
	keep: string
	can_remove: boolean
}

export interface ModrinthEquivalent {
	relative_path: string
	file_name: string
	name: string
	version: string
	project_id: string
	version_id: string
	modrinth_file_name: string
}

export interface ModReport {
	game_version: string
	loader: string
	files: CheckedModFile[]
	newly_linked: string[]
	duplicates: DuplicateModGroup[]
	modrinth_equivalents: ModrinthEquivalent[]
	curseforge_checked: boolean
}

/** Links unknown mods to CurseForge and finds duplicates and the same versions on Modrinth. */
export async function plus_mods_check(instanceId: string): Promise<ModReport> {
	return await invoke('plugin:plus|plus_mods_check', { instanceId })
}

/** Removes one copy of a duplicated mod after a snapshot. Returns the snapshot's id. */
export async function plus_mods_remove_duplicate(
	instanceId: string,
	removePath: string,
	keepPath: string,
): Promise<string> {
	return await invoke('plugin:plus|plus_mods_remove_duplicate', {
		instanceId,
		removePath,
		keepPath,
	})
}

export async function plus_mods_switch_to_modrinth(
	instanceId: string,
	relativePath: string,
	versionId: string,
): Promise<{ snapshot_id: string; new_path: string }> {
	return await invoke('plugin:plus|plus_mods_switch_to_modrinth', {
		instanceId,
		relativePath,
		versionId,
	})
}

export interface WorldBackupSchedule {
	enabled: boolean
	interval_hours: number
	keep: number
}

export type WorldBackupKind = 'automatic' | 'manual' | 'before_restore'

export interface WorldBackup {
	file_name: string
	created: string
	size: number
	kind: WorldBackupKind
}

export interface WorldBackups {
	world: string
	exists: boolean
	backups: WorldBackup[]
}

export interface InstanceBackups {
	schedule: WorldBackupSchedule
	worlds: WorldBackups[]
}

export async function plus_world_backups_list(instanceId: string): Promise<InstanceBackups> {
	return await invoke('plugin:plus|plus_world_backups_list', { instanceId })
}

export async function plus_world_backups_set_schedule(
	instanceId: string,
	schedule: WorldBackupSchedule,
): Promise<WorldBackupSchedule> {
	return await invoke('plugin:plus|plus_world_backups_set_schedule', { instanceId, schedule })
}

export async function plus_world_backup_now(
	instanceId: string,
	world: string,
): Promise<WorldBackup> {
	return await invoke('plugin:plus|plus_world_backup_now', { instanceId, world })
}

/** Replaces a world with a backup. The world as it is now is backed up first. */
export async function plus_world_backup_restore(
	instanceId: string,
	world: string,
	fileName: string,
): Promise<{ saved_current_as: string | null }> {
	return await invoke('plugin:plus|plus_world_backup_restore', { instanceId, world, fileName })
}

export async function plus_world_backup_delete(
	instanceId: string,
	world: string,
	fileName: string,
): Promise<void> {
	await invoke('plugin:plus|plus_world_backup_delete', { instanceId, world, fileName })
}

export async function plus_world_backups_folder(): Promise<string> {
	return await invoke('plugin:plus|plus_world_backups_folder')
}

/** Moves every world backup to `folder`, or back to Pawrinth's data folder for `null`. */
export async function plus_world_backups_move(folder: string | null): Promise<string> {
	return await invoke('plugin:plus|plus_world_backups_move', { folder })
}

export type PerformanceJob =
	| 'rendering'
	| 'game_logic'
	| 'memory'
	| 'loading'
	| 'entities'
	| 'drawing'

export type PerformanceOutcome =
	| { status: 'added'; name: string }
	| { status: 'already_has'; name: string }
	| { status: 'no_version' }
	| { status: 'failed'; detail: string | null }

export interface PerformanceResult {
	job: PerformanceJob
	outcome: PerformanceOutcome
}

/** Adds well-known performance mods for each job the instance doesn't have covered yet. */
export async function plus_performance_mods_add(instanceId: string): Promise<PerformanceResult[]> {
	return await invoke('plugin:plus|plus_performance_mods_add', { instanceId })
}

export interface InstanceSize {
	id: string
	name: string
	bytes: number
}

export interface StorageReport {
	instances: InstanceSize[]
	game_files: number
	java: number
	downloads: number
	world_backups: number
	orphaned_backups: number
	old_logs: number
	backups_folder: string
	backups_folder_chosen: boolean
}

export type StorageCleanup = 'orphaned_backups' | 'old_logs'

export async function plus_storage_report(): Promise<StorageReport> {
	return await invoke('plugin:plus|plus_storage_report')
}

/** Returns how many bytes were freed. */
export async function plus_storage_clean(cleanup: StorageCleanup): Promise<number> {
	return await invoke('plugin:plus|plus_storage_clean', { cleanup })
}

export async function plus_theme_file_read(path: string): Promise<string> {
	return await invoke('plugin:plus|plus_theme_file_read', { path })
}

export async function plus_theme_file_save(path: string, contents: string): Promise<void> {
	await invoke('plugin:plus|plus_theme_file_save', { path, contents })
}

export type NewsCategory =
	| 'release'
	| 'update'
	| 'feature'
	| 'maintenance'
	| 'compatibility'
	| 'community'
	| 'announcement'

export interface PlusNewsArticle {
	title: string
	summary: string
	date: string
	link: string
	thumbnail: string | null
	category: NewsCategory
}

export interface PlusNewsFeed {
	configured: boolean
	articles: PlusNewsArticle[]
	all_news_url: string | null
}

export async function plus_news_feed(): Promise<PlusNewsFeed> {
	return await invoke('plugin:plus|plus_news_feed')
}

export type DiscordProblem =
	| { kind: 'not_running' | 'blocked' | 'application_refused' | 'no_reply' }
	| { kind: 'activity_refused'; message: string }

export interface DiscordStatus {
	enabled: boolean
	application: 'built_in' | 'custom'
	connected: boolean
	problem: DiscordProblem | null
	install_button: boolean
}

export interface DiscordCheck {
	status: DiscordStatus
	application_known: boolean | null
	application_name: string | null
	logo_image: string
	logo_uploaded: boolean | null
}

export interface DiscordPresence {
	details: string
	state: string | null
	started_at: number | null
	logo_image: string
	logo_text: string
	badge: { image: string; text: string } | null
	buttons: { label: string; url: string }[]
}

export interface DiscordPreview {
	idle: DiscordPresence
	playing: DiscordPresence
}

export async function plus_discord_status(): Promise<DiscordStatus> {
	return await invoke('plugin:plus|plus_discord_status')
}

export async function plus_discord_preview(): Promise<DiscordPreview> {
	return await invoke('plugin:plus|plus_discord_preview')
}

export async function plus_discord_refresh(): Promise<void> {
	await invoke('plugin:plus|plus_discord_refresh')
}

export async function plus_discord_check(): Promise<DiscordCheck> {
	return await invoke('plugin:plus|plus_discord_check')
}

export interface PlayerSkin {
	id: string
	name: string
	model: 'CLASSIC' | 'SLIM'
	texture: string | null
	texture_key: string | null
}

export type SkinLookup =
	| { status: 'found'; player: PlayerSkin }
	| { status: 'not_found' | 'rate_limited' | 'unavailable' }

export async function plus_skin_lookup(query: string): Promise<SkinLookup> {
	return await invoke('plugin:plus|plus_skin_lookup', { query })
}

export interface GallerySkin {
	id: string
	name: string | null
	texture_hash: string
}

export type GalleryPage =
	| { status: 'ok'; skins: GallerySkin[]; next: string | null }
	| { status: 'rate_limited' | 'key_rejected' | 'unavailable' }

export interface GallerySkinDetails {
	model: 'CLASSIC' | 'SLIM' | null
	tags: string[]
	views: number | null
}

export async function plus_skin_gallery(
	query: string | null,
	after: string | null,
): Promise<GalleryPage> {
	return await invoke('plugin:plus|plus_skin_gallery', { query, after })
}

export async function plus_skin_gallery_details(id: string): Promise<GallerySkinDetails | null> {
	return await invoke('plugin:plus|plus_skin_gallery_details', { id })
}

export interface MineskinKeyStatus {
	hint: string | null
	store_available: boolean
}

export interface MineskinKeyOutcome {
	check: 'valid' | 'rejected' | 'rate_limited' | 'service_error' | 'unreachable' | 'malformed'
	saved: boolean
}

export async function plus_mineskin_key_status(): Promise<MineskinKeyStatus> {
	return await invoke('plugin:plus|plus_mineskin_key_status')
}

export async function plus_mineskin_key_save(key: string): Promise<MineskinKeyOutcome> {
	return await invoke('plugin:plus|plus_mineskin_key_save', { key })
}

export async function plus_mineskin_key_remove(): Promise<void> {
	await invoke('plugin:plus|plus_mineskin_key_remove')
}

export async function plus_skin_file_save(path: string, bytes: Uint8Array): Promise<void> {
	await invoke('plugin:plus|plus_skin_file_save', { path, bytes: Array.from(bytes) })
}

export async function plus_background_import(path: string): Promise<string> {
	return await invoke('plugin:plus|plus_background_import', { path })
}

export interface MinecraftFolder {
	path: string
	saves: number
	versions: number
}

export async function plus_detect_minecraft_folder(): Promise<MinecraftFolder | null> {
	return await invoke('plugin:plus|plus_detect_minecraft_folder')
}
