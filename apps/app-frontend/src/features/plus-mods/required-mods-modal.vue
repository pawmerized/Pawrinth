<script setup lang="ts">
import { DownloadIcon, PlayIcon, PowerIcon, SpinnerIcon, XIcon } from '@modrinth/assets'
import {
	Avatar,
	Button,
	Checkbox,
	defineMessages,
	injectNotificationManager,
	NewModal,
	useVIntl,
} from '@modrinth/ui'
import { computed, ref, watch } from 'vue'

import { toggle_disable_project } from '@/helpers/instance'
import { type LibraryMod, type MissingRequirement, plus_mods_install } from '@/helpers/plus'

import { requiredModsRequest } from './required-mods'

const { formatMessage } = useVIntl()
const { handleError, addNotification } = injectNotificationManager()

const modal = ref<InstanceType<typeof NewModal> | null>(null)
const chosen = ref<Set<string>>(new Set())
const installing = ref(false)

const messages = defineMessages({
	title: { id: 'plus.required-mods.title', defaultMessage: 'Mods are missing' },
	intro: {
		id: 'plus.required-mods.intro',
		defaultMessage:
			'Some turned-on mods need mods that are missing or turned off, so the game will probably crash while loading.',
	},
	neededBy: { id: 'plus.required-mods.needed-by', defaultMessage: 'Needed by {names}' },
	install: { id: 'plus.required-mods.install', defaultMessage: 'Install {name} from Modrinth' },
	turnOn: { id: 'plus.required-mods.turn-on', defaultMessage: 'Turn {name} back on' },
	turnOnAndPlay: { id: 'plus.required-mods.turn-on-and-play', defaultMessage: 'Turn on and play' },
	notFound: {
		id: 'plus.required-mods.not-found',
		defaultMessage: 'Not found on Modrinth for this version. Look for it under Add content.',
	},
	installAndPlay: { id: 'plus.required-mods.install-and-play', defaultMessage: 'Install and play' },
	playAnyway: { id: 'plus.required-mods.play-anyway', defaultMessage: 'Play anyway' },
	cancel: { id: 'plus.required-mods.cancel', defaultMessage: 'Cancel' },
	notInstalled: {
		id: 'plus.required-mods.not-installed',
		defaultMessage: "Couldn't install {names}",
	},
})

const request = computed(() => requiredModsRequest.value)

watch(requiredModsRequest, (value) => {
	if (!value) {
		modal.value?.hide()
		return
	}
	chosen.value = new Set(value.missing.flatMap((item) => fixOf(item) ?? []))
	modal.value?.show()
})

/** What fixes a missing mod, as a key in `chosen`. */
function fixOf(item: MissingRequirement): string | null {
	if (item.turned_off) return `on:${item.turned_off.path}`
	return item.modrinth ? item.modrinth.project_id : null
}

function toggle(key: string, on: boolean): void {
	const next = new Set(chosen.value)
	if (on) next.add(key)
	else next.delete(key)
	chosen.value = next
}

const installsAny = computed(() =>
	(request.value?.missing ?? []).some(
		(item) => !item.turned_off && item.modrinth && chosen.value.has(item.modrinth.project_id),
	),
)

function finish(play: boolean): void {
	const current = requiredModsRequest.value
	requiredModsRequest.value = null
	current?.finish(play)
}

async function installAndPlay(): Promise<void> {
	const current = request.value
	if (!current) return
	const turnOn = current.missing.flatMap((item) =>
		item.turned_off && chosen.value.has(`on:${item.turned_off.path}`) ? [item.turned_off.path] : [],
	)
	const mods: LibraryMod[] = current.missing.flatMap((item) =>
		!item.turned_off && item.modrinth && chosen.value.has(item.modrinth.project_id)
			? [
					{
						source: 'modrinth',
						project_id: item.modrinth.project_id,
						name: item.modrinth.name,
						slug: item.modrinth.slug,
						icon_url: item.modrinth.icon_url,
						auto_install: true,
					},
				]
			: [],
	)
	installing.value = true
	try {
		for (const path of turnOn) await toggle_disable_project(current.instanceId, path, true)
		const report = mods.length > 0 ? await plus_mods_install(current.instanceId, mods) : null
		const failed = (report?.skipped ?? []).filter((item) => item.reason !== 'already_installed')
		if (failed.length > 0) {
			addNotification({
				type: 'warning',
				title: formatMessage(messages.notInstalled, {
					names: failed.map((item) => item.name).join(', '),
				}),
			})
		}
		finish(true)
	} catch (error) {
		handleError(error as Error)
	} finally {
		installing.value = false
	}
}
</script>

<template>
	<NewModal
		ref="modal"
		:header="formatMessage(messages.title)"
		max-width="560px"
		:on-hide="() => finish(false)"
	>
		<div v-if="request" class="flex flex-col gap-4">
			<p class="m-0 text-secondary">{{ formatMessage(messages.intro) }}</p>
			<ul class="m-0 flex list-none flex-col gap-3 p-0">
				<li
					v-for="item in request.missing"
					:key="item.id"
					class="flex flex-col gap-1 rounded-xl bg-surface-2 p-3"
				>
					<span class="font-semibold text-contrast">
						{{ item.turned_off?.name ?? item.modrinth?.name ?? item.id }}
					</span>
					<span class="text-sm text-secondary">
						{{ formatMessage(messages.neededBy, { names: item.needed_by.join(', ') }) }}
					</span>
					<Checkbox
						v-if="item.turned_off"
						:model-value="chosen.has(`on:${item.turned_off.path}`)"
						@update:model-value="toggle(`on:${item.turned_off.path}`, $event)"
					>
						{{ formatMessage(messages.turnOn, { name: item.turned_off.name }) }}
					</Checkbox>
					<Checkbox
						v-else-if="item.modrinth"
						:model-value="chosen.has(item.modrinth.project_id)"
						@update:model-value="toggle(item.modrinth.project_id, $event)"
					>
						<span class="flex items-center gap-2">
							<Avatar :src="item.modrinth.icon_url ?? undefined" size="24px" alt="" />
							{{ formatMessage(messages.install, { name: item.modrinth.name }) }}
						</span>
					</Checkbox>
					<span v-else class="text-sm">{{ formatMessage(messages.notFound) }}</span>
				</li>
			</ul>
			<div class="flex flex-wrap justify-end gap-2">
				<Button :disabled="installing" @click="finish(false)">
					<XIcon />
					{{ formatMessage(messages.cancel) }}
				</Button>
				<Button :disabled="installing" @click="finish(true)">
					<PlayIcon />
					{{ formatMessage(messages.playAnyway) }}
				</Button>
				<Button
					v-if="chosen.size > 0"
					type="colored"
					color="brand"
					:disabled="installing"
					@click="installAndPlay"
				>
					<SpinnerIcon v-if="installing" class="animate-spin" />
					<DownloadIcon v-else-if="installsAny" />
					<PowerIcon v-else />
					{{ formatMessage(installsAny ? messages.installAndPlay : messages.turnOnAndPlay) }}
				</Button>
			</div>
		</div>
	</NewModal>
</template>
