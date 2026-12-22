<script setup lang="ts">
import { CheckIcon, GaugeIcon, SpinnerIcon } from '@modrinth/assets'
import {
	Button,
	defineMessages,
	injectNotificationManager,
	type MessageDescriptor,
	NewModal,
	useVIntl,
} from '@modrinth/ui'
import { computed, ref } from 'vue'

import {
	type PerformanceJob,
	type PerformanceOutcome,
	type PerformanceResult,
	plus_performance_mods_add,
} from '@/helpers/plus'

const props = defineProps<{
	instanceId: string
}>()

const emit = defineEmits<{
	changed: []
}>()

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()

const modal = ref<InstanceType<typeof NewModal> | null>(null)
const adding = ref(false)
const results = ref<PerformanceResult[] | null>(null)

const messages = defineMessages({
	title: { id: 'plus.performance.title', defaultMessage: 'Add performance mods' },
	intro: {
		id: 'plus.performance.intro',
		defaultMessage:
			"Adds a well-known mod for each of these jobs, picking a version made for this instance's Minecraft version and loader. Jobs a mod in the instance already does are left alone, and so are mods that clash with one you have, such as OptiFine.",
	},
	add: { id: 'plus.performance.add', defaultMessage: 'Add mods' },
	adding: { id: 'plus.performance.adding', defaultMessage: 'Adding mods…' },
	added: { id: 'plus.performance.added', defaultMessage: 'Added {name}' },
	alreadyHas: { id: 'plus.performance.already-has', defaultMessage: '{name} already does this' },
	noVersion: {
		id: 'plus.performance.no-version',
		defaultMessage: 'No mod for this Minecraft version and loader yet',
	},
	failed: { id: 'plus.performance.failed', defaultMessage: "Couldn't add it: {detail}" },
	unknownError: { id: 'plus.performance.unknown-error', defaultMessage: 'unknown error' },
	done: { id: 'plus.performance.done', defaultMessage: 'Done' },
})

const jobs = defineMessages({
	rendering: {
		id: 'plus.performance.job.rendering',
		defaultMessage: 'Faster rendering (Sodium, or Embeddium on older Forge)',
	},
	game_logic: {
		id: 'plus.performance.job.game-logic',
		defaultMessage: 'Faster game logic (Lithium, or Canary on older Forge)',
	},
	memory: { id: 'plus.performance.job.memory', defaultMessage: 'Less memory used (FerriteCore)' },
	loading: { id: 'plus.performance.job.loading', defaultMessage: 'Faster loading (ModernFix)' },
	entities: {
		id: 'plus.performance.job.entities',
		defaultMessage: "Skips drawing what you can't see (Entity Culling)",
	},
	drawing: {
		id: 'plus.performance.job.drawing',
		defaultMessage: 'Faster text, maps and menus (ImmediatelyFast)',
	},
}) satisfies Record<PerformanceJob, MessageDescriptor>

const jobOrder = Object.keys(jobs) as PerformanceJob[]
const outcomes = computed(
	() => new Map(results.value?.map((result) => [result.job, result.outcome]) ?? []),
)

function outcomeText(outcome: PerformanceOutcome): string {
	switch (outcome.status) {
		case 'added':
			return formatMessage(messages.added, { name: outcome.name })
		case 'already_has':
			return formatMessage(messages.alreadyHas, { name: outcome.name })
		case 'no_version':
			return formatMessage(messages.noVersion)
		default:
			return formatMessage(messages.failed, {
				detail: outcome.detail ?? formatMessage(messages.unknownError),
			})
	}
}

function show(event?: MouseEvent): void {
	results.value = null
	modal.value?.show(event)
}

async function add(): Promise<void> {
	adding.value = true
	try {
		results.value = await plus_performance_mods_add(props.instanceId)
		if (results.value.some((result) => result.outcome.status === 'added')) emit('changed')
	} catch (error) {
		handleError(error as Error)
	} finally {
		adding.value = false
	}
}

defineExpose({ show })
</script>

<template>
	<NewModal ref="modal" :header="formatMessage(messages.title)" max-width="560px">
		<div class="flex flex-col gap-4">
			<p class="m-0 text-secondary">{{ formatMessage(messages.intro) }}</p>
			<ul class="m-0 flex list-none flex-col gap-2 p-0">
				<li v-for="job in jobOrder" :key="job" class="flex flex-col">
					<span class="text-contrast">{{ formatMessage(jobs[job]) }}</span>
					<span
						v-if="outcomes.get(job)"
						class="text-sm"
						:class="outcomes.get(job)?.status === 'added' ? 'text-brand' : 'text-secondary'"
					>
						{{ outcomeText(outcomes.get(job)!) }}
					</span>
				</li>
			</ul>
			<div class="flex justify-end gap-2">
				<Button v-if="results" @click="modal?.hide()">
					<CheckIcon />
					{{ formatMessage(messages.done) }}
				</Button>
				<Button v-else type="colored" color="brand" :disabled="adding" @click="add">
					<SpinnerIcon v-if="adding" class="animate-spin" />
					<GaugeIcon v-else />
					{{ formatMessage(adding ? messages.adding : messages.add) }}
				</Button>
			</div>
		</div>
	</NewModal>
</template>
