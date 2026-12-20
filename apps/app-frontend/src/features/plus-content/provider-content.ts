import type { Labrinth } from '@modrinth/api-client'
import {
	commonMessages,
	type ContentItem,
	defineMessages,
	useDebugLogger,
	useVIntl,
} from '@modrinth/ui'
import { type Ref, shallowRef, watch } from 'vue'

import { curseforgeKeyRevision } from '@/features/plus-curseforge/key-state'
import { installedRowView, toVersionView } from '@/features/plus-curseforge/project-adapter'
import { switchCurseforgeFile } from '@/features/plus-curseforge/website-downloads'
import { HORIZON_LOADER } from '@/features/plus-horizon/horizon'
import {
	type HorizonPack,
	installedPath,
	KIND_PATHS,
	plus_horizon_packs,
} from '@/features/plus-horizon/horizon-packs'
import { useInstanceLoader } from '@/features/plus-horizon/instance-loader'
import {
	type CfFile,
	type CfInstalledFile,
	plus_cf_changelog,
	plus_cf_install_options,
	plus_cf_installed,
} from '@/helpers/plus'
import type { GameInstance } from '@/helpers/types'

type Version = Labrinth.Versions.v2.Version

const messages = defineMessages({
	curseforgeSource: { id: 'plus.content.curseforge-source', defaultMessage: 'CurseForge' },
})

const CURSEFORGE_PREFIX = 'curseforge:'

/** CurseForge ids in the content list, kept apart from Modrinth's. */
export function curseforgeId(id: number): string {
	return `${CURSEFORGE_PREFIX}${id}`
}

/** The CurseForge id behind a content list id, or `null` for another site's. */
export function parseCurseforgeId(id: string | null | undefined): number | null {
	return id?.startsWith(CURSEFORGE_PREFIX) ? Number(id.slice(CURSEFORGE_PREFIX.length)) : null
}

function withoutDisabledSuffix(path: string): string {
	return path.replace(/\.disabled$/, '')
}

/** Files from CurseForge and Horizon's registry, shown in an instance's content like Modrinth's. */
export function useProviderContent(
	instance: Ref<GameInstance>,
	items: Readonly<Ref<ContentItem[] | null | undefined>>,
) {
	const { formatMessage } = useVIntl()
	const debug = useDebugLogger('Plus:ProviderContent')
	const loaderOf = useInstanceLoader()

	const curseforgeFiles = shallowRef(new Map<string, CfInstalledFile>())
	const horizonFiles = shallowRef(new Map<string, HorizonPack>())
	const versions = new Map<string, Version>()

	/** Keeps the files' details, so one can be named and its changelog found when it's chosen. */
	function remember(files: CfFile[]): Version[] {
		return files.map((file) => {
			const id = curseforgeId(file.id)
			const view =
				versions.get(id) ??
				({
					...toVersionView(file),
					id,
					project_id: curseforgeId(file.modId),
				} as unknown as Version)
			versions.set(id, view)
			return view
		})
	}

	async function refreshCurseforge(): Promise<void> {
		const instanceId = instance.value.id
		try {
			const files = await plus_cf_installed(instanceId)
			if (instanceId !== instance.value.id) return
			remember(files.flatMap((file) => [file.current_file ?? [], file.update ?? []].flat()))
			curseforgeFiles.value = new Map(
				files.map((file) => [withoutDisabledSuffix(file.relative_path), file]),
			)
		} catch (error) {
			debug('Could not read CurseForge files', error)
		}
	}

	async function refreshHorizon(): Promise<void> {
		const instanceId = instance.value.id
		if (loaderOf(instance.value) !== HORIZON_LOADER) {
			horizonFiles.value = new Map()
			return
		}
		try {
			const packs = await Promise.all([
				plus_horizon_packs(instanceId, 'resource_pack'),
				plus_horizon_packs(instanceId, 'shader'),
			])
			if (instanceId !== instance.value.id) return
			horizonFiles.value = new Map(
				packs.flat().flatMap((pack) => {
					const path = installedPath(pack)
					return path ? [[path, pack] as const] : []
				}),
			)
		} catch (error) {
			debug('Could not read Horizon packs', error)
		}
	}

	const paths = () => items.value?.map((item) => item.file_path).join('|')
	watch(
		[() => instance.value.id, paths, curseforgeKeyRevision],
		() => {
			if (items.value) void refreshCurseforge()
		},
		{ immediate: true },
	)
	watch(
		[() => instance.value.id, paths, () => loaderOf(instance.value)],
		() => {
			if (items.value) void refreshHorizon()
		},
		{ immediate: true },
	)

	/** The CurseForge file behind an item. Anything Modrinth recognizes is Modrinth's. */
	function fileOf(item: ContentItem): CfInstalledFile | undefined {
		if (!item.file_path || (item.project && parseCurseforgeId(item.project.id) === null)) {
			return undefined
		}
		return curseforgeFiles.value.get(withoutDisabledSuffix(item.file_path))
	}

	function horizonPackOf(item: ContentItem): HorizonPack | undefined {
		if (!item.file_path || (item.project && !item.project.id.startsWith('horizon:'))) {
			return undefined
		}
		return horizonFiles.value.get(withoutDisabledSuffix(item.file_path))
	}

	function viewOf(file: CfInstalledFile) {
		return installedRowView(file, instance.value.id, formatMessage(messages.curseforgeSource))
	}

	/** Names a file from its site and offers that site's update. Modrinth's are left alone. */
	function identify(item: ContentItem): ContentItem {
		if (item.project) return item
		const title = item.embedded_metadata?.name ?? item.file_name.replace('.disabled', '')
		const iconUrl = item.embedded_metadata?.icon_url ?? null

		const file = fileOf(item)
		if (file) {
			const view = viewOf(file)
			return {
				...item,
				project: {
					id: curseforgeId(file.project_id),
					slug: '',
					title: view.title ?? title,
					icon_url: view.iconUrl ?? iconUrl ?? undefined,
				},
				version: {
					id: curseforgeId(file.file_id),
					version_number:
						view.versionNumber ??
						item.embedded_metadata?.version ??
						formatMessage(commonMessages.unknownLabel),
					file_name: item.file_name,
				},
				owner: view.owner,
				has_update: !!file.update,
				update_version_id: file.update ? curseforgeId(file.update.id) : null,
				external: false,
			}
		}

		const pack = horizonPackOf(item)
		if (!pack) return item
		return {
			...item,
			project: {
				id: `horizon:${pack.id}`,
				slug: '',
				title: pack.name,
				icon_url: pack.icon ?? iconUrl ?? undefined,
			},
			// Once an update is out, the registry no longer says which version the file is.
			version: pack.update_available
				? undefined
				: {
						id: `horizon:${pack.id}`,
						version_number: pack.version,
						file_name: item.file_name,
					},
			owner: {
				id: `horizon:${pack.id}`,
				name: pack.authors.join(', '),
				type: 'user',
				link: pack.page_url,
			},
			external: false,
		}
	}

	function projectLink(item: ContentItem) {
		const file = fileOf(item)
		if (file) return viewOf(file).projectLink
		const pack = horizonPackOf(item)
		return pack
			? { path: `/horizon/${KIND_PATHS[pack.kind]}`, query: { i: instance.value.id } }
			: undefined
	}

	async function fetchProjectVersions(projectId: number): Promise<Version[]> {
		const options = await plus_cf_install_options(instance.value.id, projectId, true, null)
		return remember(options.files.map((option) => option.file))
	}

	/** The version with its changelog, which CurseForge only gives one file at a time. */
	async function fetchVersion(versionId: string): Promise<Version> {
		const version = versions.get(versionId)
		const projectId = parseCurseforgeId(version?.project_id)
		const fileId = parseCurseforgeId(versionId)
		if (!version || projectId === null || fileId === null) {
			throw new Error(`CurseForge file ${versionId} isn't known`)
		}
		if (version.changelog != null) return version
		const full = {
			...version,
			changelog: await plus_cf_changelog(projectId, fileId).catch(() => ''),
		}
		versions.set(versionId, full)
		return full
	}

	async function switchVersion(file: CfInstalledFile, versionId: string): Promise<void> {
		const fileId = parseCurseforgeId(versionId)
		if (fileId === null) return
		await switchCurseforgeFile(instance.value.id, file.relative_path, file.project_id, fileId)
		await refreshCurseforge()
	}

	return {
		identify,
		fileOf,
		projectLink,
		remember,
		fetchProjectVersions,
		fetchVersion,
		knownVersion: (versionId: string) => versions.get(versionId),
		switchVersion,
		refreshCurseforge,
	}
}

export type ProviderContent = ReturnType<typeof useProviderContent>
