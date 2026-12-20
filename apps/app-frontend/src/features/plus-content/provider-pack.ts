import type { ManagedContentUpdate } from '@modrinth/ui'
import { computed, type Ref, ref, watch } from 'vue'

import { injectModpackInstall } from '@/features/plus-curseforge/modpack-install-context'
import type TechnicInstall from '@/features/plus-technic/technic-install.vue'
import { technicPackPath, technicPreparing } from '@/features/plus-technic/technic-state'
import { packUpdates, refreshPackUpdates } from '@/features/plus-updates/pack-updates'
import {
	type CfPackInfo,
	plus_cf_files,
	plus_cf_pack_list,
	plus_technic_installed,
	type TechnicInstalledPack,
} from '@/helpers/plus'
import type { GameInstance } from '@/helpers/types'

import { curseforgeId, parseCurseforgeId, type ProviderContent } from './provider-content'

/** The CurseForge or Technic modpack an instance was installed from, and its updates. */
export function useProviderPack(instance: Ref<GameInstance>, content: ProviderContent) {
	const modpackInstall = injectModpackInstall()
	const technicInstaller = ref<InstanceType<typeof TechnicInstall> | null>(null)
	const curseforgePack = ref<CfPackInfo | null>(null)
	const technicPack = ref<TechnicInstalledPack | null>(null)
	const packUpdate = computed(() => packUpdates.value.get(instance.value.id) ?? null)

	async function refresh() {
		if (instance.value.link?.type !== 'imported_modpack') {
			curseforgePack.value = null
			technicPack.value = null
			return
		}
		const instanceId = instance.value.id
		const [packs, technicPacks] = await Promise.all([
			plus_cf_pack_list().catch(() => []),
			plus_technic_installed().catch(() => []),
		])
		if (instanceId !== instance.value.id) return
		curseforgePack.value = packs.find((pack) => pack.instance_id === instanceId) ?? null
		technicPack.value = curseforgePack.value
			? null
			: (technicPacks.find((pack) => pack.instance_id === instanceId) ?? null)
	}

	void refreshPackUpdates()
	watch(
		() => [instance.value.id, JSON.stringify(instance.value.link)],
		() => void refresh(),
		{ immediate: true },
	)

	const update = computed<ManagedContentUpdate | undefined>(() => {
		const pack = curseforgePack.value
		if (!pack?.project_id) return undefined
		const currentVersionId = curseforgeId(pack.file_id)
		const latest = packUpdate.value?.latest_id
		return {
			currentVersionId,
			initialVersionId: latest ? curseforgeId(Number(latest)) : currentVersionId,
			fetchVersions: async () => {
				const files = await plus_cf_files(pack.project_id, null, null)
				return content.remember(
					files.filter((file) => file.downloadUrl || file.id === pack.file_id),
				)
			},
			install: async (version) => {
				const fileId = parseCurseforgeId(version.id)
				if (fileId === null) return
				await modpackInstall.value?.update(
					instance.value.id,
					{ id: pack.project_id, name: pack.name },
					fileId,
				)
			},
		}
	})

	/** Technic only offers a pack's latest version, so there is nothing to choose. */
	const primaryAction = computed(() => {
		const pack = technicPack.value
		return pack && packUpdate.value
			? () => void technicInstaller.value?.install(pack.slug, pack.name, instance.value.id)
			: undefined
	})

	const link = computed(() => {
		if (curseforgePack.value) {
			if (!curseforgePack.value.project_id) return undefined
			return {
				path: `/curseforge/project/${curseforgePack.value.project_id}`,
				query: { i: instance.value.id },
			}
		}
		return technicPack.value ? technicPackPath(technicPack.value.slug) : undefined
	})

	return {
		technicInstaller,
		curseforgePack,
		refresh,
		update,
		primaryAction,
		link,
		version: computed(() => curseforgePack.value?.version ?? technicPack.value?.version),
		updateAvailable: computed(() => !!packUpdate.value),
		busy: computed(() => !!technicPack.value && technicPreparing.value === technicPack.value.slug),
	}
}

export type ProviderPack = ReturnType<typeof useProviderPack>
