<script setup lang="ts">
import { BoxIcon, CompassIcon, GlobeIcon, SearchIcon, SettingsIcon } from '@modrinth/assets'
import { defineMessages, injectNotificationManager, Input, NewModal, useVIntl } from '@modrinth/ui'
import { useEventListener } from '@vueuse/core'
import { type Component, computed, nextTick, ref, watch } from 'vue'
import { useRouter } from 'vue-router'

import { list } from '@/helpers/instance'
import type { GameInstance } from '@/helpers/types'
import {
	getRecentWorlds,
	startJoinServer,
	startJoinSingleplayerWorld,
} from '@/platform/app-lib/worlds/commands'
import type { WorldWithInstance } from '@/platform/app-lib/worlds/types'

const props = defineProps<{
	/** The settings tabs' names, in order. */
	settingsTabs: string[]
	openSettingsTab: (index: number) => void
}>()

const MAX_RESULTS = 30
const RECENT_WORLDS = 50

type Item = { key: string; label: string; detail: string; icon: Component; run: () => void }

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()
const router = useRouter()

const modal = ref<InstanceType<typeof NewModal> | null>(null)
const results = ref<HTMLElement | null>(null)
const content = ref<HTMLElement | null>(null)
const query = ref('')
const selected = ref(0)
const instances = ref<GameInstance[]>([])
const worlds = ref<WorldWithInstance[]>([])
const open = ref(false)

const messages = defineMessages({
	title: { id: 'plus.quick-search.title', defaultMessage: 'Quick search' },
	placeholder: {
		id: 'plus.quick-search.placeholder',
		defaultMessage: 'Instances, worlds, pages and settings',
	},
	instance: { id: 'plus.quick-search.instance', defaultMessage: 'Instance · {version}' },
	world: { id: 'plus.quick-search.world', defaultMessage: 'Play world · {instance}' },
	server: { id: 'plus.quick-search.server', defaultMessage: 'Join server · {instance}' },
	page: { id: 'plus.quick-search.page', defaultMessage: 'Page' },
	setting: { id: 'plus.quick-search.setting', defaultMessage: 'Settings' },
	home: { id: 'plus.quick-search.home', defaultMessage: 'Home' },
	mods: { id: 'plus.quick-search.mods', defaultMessage: 'Discover mods' },
	modpacks: { id: 'plus.quick-search.modpacks', defaultMessage: 'Discover modpacks' },
	skins: { id: 'plus.quick-search.skins', defaultMessage: 'Skins' },
	screenshots: { id: 'plus.quick-search.screenshots', defaultMessage: 'Screenshots' },
	nothing: { id: 'plus.quick-search.nothing', defaultMessage: 'Nothing matches.' },
	hint: {
		id: 'plus.quick-search.hint',
		defaultMessage: 'Enter opens it. Ctrl+K opens this from anywhere.',
	},
})

const pages: [typeof messages.home, string][] = [
	[messages.home, '/'],
	[messages.mods, '/browse/mod'],
	[messages.modpacks, '/browse/modpack'],
	[messages.skins, '/skins'],
	[messages.screenshots, '/screenshots'],
]

const items = computed<Item[]>(() => {
	const names = new Map(instances.value.map((instance) => [instance.id, instance.name]))
	return [
		...instances.value.map((instance) => ({
			key: `instance:${instance.id}`,
			label: instance.name,
			detail: formatMessage(messages.instance, { version: instance.game_version }),
			icon: BoxIcon,
			run: () => void router.push(`/instance/${encodeURIComponent(instance.id)}`),
		})),
		...worlds.value.map((world) => {
			const instance = names.get(world.instance_id) ?? ''
			return {
				key: `world:${world.instance_id}:${world.type === 'server' ? world.address : world.path}`,
				label: world.name,
				detail: formatMessage(world.type === 'server' ? messages.server : messages.world, {
					instance,
				}),
				icon: GlobeIcon,
				run: () =>
					void (
						world.type === 'server'
							? startJoinServer(world.instance_id, world.address)
							: startJoinSingleplayerWorld(world.instance_id, world.path)
					).catch(handleError),
			}
		}),
		...pages.map(([name, path]) => ({
			key: `page:${path}`,
			label: formatMessage(name),
			detail: formatMessage(messages.page),
			icon: CompassIcon,
			run: () => void router.push(path),
		})),
		...props.settingsTabs.map((name, index) => ({
			key: `setting:${index}`,
			label: name,
			detail: formatMessage(messages.setting),
			icon: SettingsIcon,
			run: () => props.openSettingsTab(index),
		})),
	]
})

const matches = computed(() => {
	const text = query.value.trim().toLowerCase()
	if (!text) return items.value.slice(0, MAX_RESULTS)
	const starting: Item[] = []
	const containing: Item[] = []
	for (const item of items.value) {
		const label = item.label.toLowerCase()
		if (label.startsWith(text)) starting.push(item)
		else if (label.includes(text) || item.detail.toLowerCase().includes(text)) containing.push(item)
	}
	return [...starting, ...containing].slice(0, MAX_RESULTS)
})

watch(matches, () => {
	selected.value = 0
})

async function show(): Promise<void> {
	if (open.value) return
	query.value = ''
	open.value = true
	modal.value?.show()
	const [foundInstances, foundWorlds] = await Promise.allSettled([
		list(),
		getRecentWorlds(RECENT_WORLDS),
	])
	instances.value = foundInstances.status === 'fulfilled' ? foundInstances.value : []
	worlds.value = foundWorlds.status === 'fulfilled' ? foundWorlds.value : []
}

function choose(item: Item | undefined): void {
	if (!item) return
	modal.value?.hide()
	item.run()
}

async function move(step: number): Promise<void> {
	const count = matches.value.length
	if (count === 0) return
	selected.value = (selected.value + step + count) % count
	await nextTick()
	results.value
		?.querySelector(`[data-index="${selected.value}"]`)
		?.scrollIntoView({ block: 'nearest' })
}

useEventListener(window, 'keydown', (event: KeyboardEvent) => {
	if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === 'k') {
		event.preventDefault()
		void show()
	}
})
</script>

<template>
	<NewModal
		ref="modal"
		:header="formatMessage(messages.title)"
		max-width="560px"
		:on-hide="() => (open = false)"
		:initial-focus="() => content?.querySelector('input') ?? null"
	>
		<div
			ref="content"
			class="flex w-[min(520px,80vw)] flex-col gap-3"
			@keydown.down.prevent="move(1)"
			@keydown.up.prevent="move(-1)"
			@keydown.enter.prevent="choose(matches[selected])"
		>
			<Input
				v-model="query"
				:icon="SearchIcon"
				:placeholder="formatMessage(messages.placeholder)"
				:spellcheck="false"
			/>
			<div ref="results" class="flex max-h-[50vh] flex-col overflow-y-auto">
				<button
					v-for="(item, index) in matches"
					:key="item.key"
					:data-index="index"
					class="flex items-center gap-3 rounded-xl border-none px-3 py-2 text-left"
					:class="index === selected ? 'bg-surface-4 text-contrast' : 'bg-transparent text-primary'"
					@mouseenter="selected = index"
					@click="choose(item)"
				>
					<component :is="item.icon" class="size-5 shrink-0 text-secondary" />
					<span class="min-w-0 flex-1 truncate font-semibold">{{ item.label }}</span>
					<span class="shrink-0 text-sm text-secondary">{{ item.detail }}</span>
				</button>
				<p v-if="matches.length === 0" class="m-0 px-3 py-2 text-secondary">
					{{ formatMessage(messages.nothing) }}
				</p>
			</div>
			<span class="text-sm text-secondary">{{ formatMessage(messages.hint) }}</span>
		</div>
	</NewModal>
</template>
