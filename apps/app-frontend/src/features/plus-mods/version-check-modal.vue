<script setup lang="ts">
import { SearchIcon, SpinnerIcon } from '@modrinth/assets'
import {
	Button,
	Combobox,
	defineMessages,
	injectNotificationManager,
	NewModal,
	useVIntl,
} from '@modrinth/ui'
import type { GameVersionTag } from '@modrinth/utils'
import { computed, ref } from 'vue'

import { type ModReadiness, plus_version_check, type VersionCheck } from '@/helpers/plus'
import { get_game_versions } from '@/helpers/tags'

const props = defineProps<{
	instanceId: string
	gameVersion: string
}>()

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()

const modal = ref<InstanceType<typeof NewModal> | null>(null)
const versions = ref<{ value: string; label: string }[]>([])
const target = ref<string | null>(null)
const checking = ref(false)
const result = ref<VersionCheck | null>(null)

const messages = defineMessages({
	title: { id: 'plus.version-check.title', defaultMessage: 'Ready for a new version?' },
	intro: {
		id: 'plus.version-check.intro',
		defaultMessage:
			"Checks which of this instance's turned-on mods already have a release for another Minecraft version and this loader. Nothing in the instance changes.",
	},
	version: { id: 'plus.version-check.version', defaultMessage: 'Minecraft version' },
	check: { id: 'plus.version-check.check', defaultMessage: 'Check' },
	summary: {
		id: 'plus.version-check.summary',
		defaultMessage: '{ready} of {total} mods are ready for {version}.',
	},
	ready: { id: 'plus.version-check.ready', defaultMessage: 'Ready ({count})' },
	notYet: { id: 'plus.version-check.not-yet', defaultMessage: 'Not ready yet ({count})' },
	unknown: {
		id: 'plus.version-check.unknown',
		defaultMessage: "Couldn't check ({count})",
	},
	unknownText: {
		id: 'plus.version-check.unknown-text',
		defaultMessage: "These didn't come from Modrinth or CurseForge, so look on their own pages.",
	},
	noMods: { id: 'plus.version-check.no-mods', defaultMessage: 'No mods are turned on.' },
})

const groups = computed(() => {
	const mods = result.value?.mods ?? []
	const of = (readiness: ModReadiness) =>
		mods.filter((mod) => mod.readiness === readiness).map((mod) => mod.name)
	return [
		{ key: 'not_yet', title: messages.notYet, names: of('not_yet') },
		{ key: 'unknown', title: messages.unknown, names: of('unknown') },
		{ key: 'ready', title: messages.ready, names: of('ready') },
	].filter((group) => group.names.length > 0)
})

async function show(event?: MouseEvent): Promise<void> {
	result.value = null
	modal.value?.show(event)
	try {
		const tags = (await get_game_versions()) as GameVersionTag[]
		const current = tags.find((tag) => tag.version === props.gameVersion)
		versions.value = tags
			.filter(
				(tag) =>
					tag.version_type === 'release' &&
					tag.version !== props.gameVersion &&
					(!current || tag.date > current.date),
			)
			.map((tag) => ({ value: tag.version, label: tag.version }))
		target.value = versions.value[0]?.value ?? null
	} catch (error) {
		handleError(error as Error)
	}
}

async function check(): Promise<void> {
	if (!target.value) return
	checking.value = true
	try {
		result.value = await plus_version_check(props.instanceId, target.value)
	} catch (error) {
		handleError(error as Error)
	} finally {
		checking.value = false
	}
}

defineExpose({ show })
</script>

<template>
	<NewModal ref="modal" :header="formatMessage(messages.title)" max-width="560px">
		<div class="flex flex-col gap-4">
			<p class="m-0">{{ formatMessage(messages.intro) }}</p>
			<div class="flex items-end gap-2">
				<label class="flex flex-1 flex-col gap-1">
					<span class="font-semibold text-contrast">{{ formatMessage(messages.version) }}</span>
					<Combobox v-model="target" :options="versions" />
				</label>
				<Button type="colored" color="brand" :disabled="!target || checking" @click="check">
					<SpinnerIcon v-if="checking" class="animate-spin" />
					<SearchIcon v-else />
					{{ formatMessage(messages.check) }}
				</Button>
			</div>

			<template v-if="result">
				<p v-if="result.mods.length === 0" class="m-0 text-secondary">
					{{ formatMessage(messages.noMods) }}
				</p>
				<template v-else>
					<p class="m-0 font-semibold text-contrast">
						{{
							formatMessage(messages.summary, {
								ready: result.mods.filter((mod) => mod.readiness === 'ready').length,
								total: result.mods.length,
								version: result.game_version,
							})
						}}
					</p>
					<div class="flex max-h-[40vh] flex-col gap-3 overflow-y-auto">
						<div v-for="group in groups" :key="group.key" class="flex flex-col gap-1">
							<span class="font-semibold">
								{{ formatMessage(group.title, { count: group.names.length }) }}
							</span>
							<span v-if="group.key === 'unknown'" class="text-sm text-secondary">
								{{ formatMessage(messages.unknownText) }}
							</span>
							<span class="text-sm text-secondary">{{ group.names.join(', ') }}</span>
						</div>
					</div>
				</template>
			</template>
		</div>
	</NewModal>
</template>
