<script setup lang="ts">
import { BugIcon, CheckIcon, PlayIcon, SpinnerIcon, XIcon } from '@modrinth/assets'
import {
	Admonition,
	Button,
	defineMessages,
	injectNotificationManager,
	NewModal,
	useVIntl,
} from '@modrinth/ui'
import { ref } from 'vue'

import { injectInstancePage } from '@/features/instances/instance-context'
import { run, toggle_disable_project } from '@/helpers/instance'
import {
	type ModSearchStatus,
	plus_mod_search_answer,
	plus_mod_search_current,
	plus_mod_search_start,
	plus_mod_search_stop,
} from '@/helpers/plus'

const props = defineProps<{
	instanceId: string
}>()

const emit = defineEmits<{
	changed: []
}>()

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()
const { playing } = injectInstancePage()

const modal = ref<InstanceType<typeof NewModal> | null>(null)
const status = ref<ModSearchStatus | null>(null)
const loaded = ref(false)
const busy = ref<'start' | 'play' | 'crashed' | 'worked' | 'stop' | 'turn-off' | null>(null)
const turnedOff = ref(false)

const messages = defineMessages({
	title: { id: 'plus.mod-search.title', defaultMessage: 'Find the broken mod' },
	intro: {
		id: 'plus.mod-search.intro',
		defaultMessage:
			'Pawrinth turns half of your mods off, you start the game, and you say whether it crashed. It repeats this until one mod is left, which takes about 9 launches for 200 mods. Mods stay on together with the mods they need.',
	},
	firstStep: {
		id: 'plus.mod-search.first-step',
		defaultMessage:
			'The first launch has every mod off, to check the crash comes from a mod at all.',
	},
	restore: {
		id: 'plus.mod-search.restore',
		defaultMessage:
			'When the search ends, or you stop it, every mod that is on now is turned back on. You can close this window between launches.',
	},
	start: { id: 'plus.mod-search.start', defaultMessage: 'Start' },
	step: {
		id: 'plus.mod-search.step',
		defaultMessage:
			'Launch {step}: {on} of {total} mods are on. About {left, plural, one {# more launch} other {# more launches}} after this one.',
	},
	stepZero: {
		id: 'plus.mod-search.step-zero',
		defaultMessage: 'Launch 1: every mod is off.',
	},
	howTo: {
		id: 'plus.mod-search.how-to',
		defaultMessage:
			'Press Play. If the game crashes or never reaches the main menu, choose It crashed. If it reaches the main menu, close the game and choose It worked.',
	},
	play: { id: 'plus.mod-search.play', defaultMessage: 'Play' },
	crashed: { id: 'plus.mod-search.crashed', defaultMessage: 'It crashed' },
	worked: { id: 'plus.mod-search.worked', defaultMessage: 'It worked' },
	stop: { id: 'plus.mod-search.stop', defaultMessage: 'Stop and turn mods back on' },
	found: { id: 'plus.mod-search.found', defaultMessage: 'The crash comes from {name}' },
	foundNeeds: {
		id: 'plus.mod-search.found-needs',
		defaultMessage:
			'It was always on together with {names}, which it needs, so one of those can be part of it.',
	},
	notMods: { id: 'plus.mod-search.not-mods', defaultMessage: "It isn't a mod" },
	notModsText: {
		id: 'plus.mod-search.not-mods-text',
		defaultMessage:
			"The game crashed with every mod off, so look at the instance's Java and memory settings, or its log.",
	},
	notFound: { id: 'plus.mod-search.not-found', defaultMessage: 'No single mod is the cause' },
	notFoundText: {
		id: 'plus.mod-search.not-found-text',
		defaultMessage:
			'The game worked with each half of the mods, so the crash probably needs two mods together.',
	},
	restored: {
		id: 'plus.mod-search.restored',
		defaultMessage: 'Every mod that was on before the search is on again.',
	},
	turnOff: { id: 'plus.mod-search.turn-off', defaultMessage: 'Turn {name} off' },
	turnedOff: { id: 'plus.mod-search.turned-off', defaultMessage: '{name} is off.' },
	done: { id: 'plus.mod-search.done', defaultMessage: 'Done' },
})

async function act(
	kind: NonNullable<typeof busy.value>,
	action: () => Promise<ModSearchStatus | null | void>,
): Promise<void> {
	busy.value = kind
	try {
		const result = await action()
		if (result !== undefined) status.value = result
		if (kind !== 'play') emit('changed')
	} catch (error) {
		handleError(error as Error)
	} finally {
		busy.value = null
	}
}

async function show(event?: MouseEvent): Promise<void> {
	loaded.value = false
	turnedOff.value = false
	modal.value?.show(event)
	try {
		status.value = await plus_mod_search_current(props.instanceId)
	} catch (error) {
		handleError(error as Error)
	} finally {
		loaded.value = true
	}
}

const start = () => act('start', () => plus_mod_search_start(props.instanceId))
const play = () =>
	act('play', async () => {
		await run(props.instanceId, null, false)
	})
const answer = (crashed: boolean) =>
	act(crashed ? 'crashed' : 'worked', () => plus_mod_search_answer(props.instanceId, crashed))
const stop = () =>
	act('stop', async () => {
		await plus_mod_search_stop(props.instanceId)
		modal.value?.hide()
		return null
	})
const turnOff = (path: string) =>
	act('turn-off', async () => {
		await toggle_disable_project(props.instanceId, path, false)
		turnedOff.value = true
	})

defineExpose({ show })
</script>

<template>
	<NewModal ref="modal" :header="formatMessage(messages.title)" max-width="600px">
		<div v-if="loaded" class="flex flex-col gap-4">
			<template v-if="!status">
				<p class="m-0">{{ formatMessage(messages.intro) }}</p>
				<p class="m-0 text-secondary">{{ formatMessage(messages.firstStep) }}</p>
				<p class="m-0 text-secondary">{{ formatMessage(messages.restore) }}</p>
				<div class="flex justify-end">
					<Button type="colored" color="brand" :disabled="busy !== null" @click="start">
						<SpinnerIcon v-if="busy === 'start'" class="animate-spin" />
						<BugIcon v-else />
						{{ formatMessage(messages.start) }}
					</Button>
				</div>
			</template>

			<template v-else-if="status.finding">
				<Admonition
					v-if="status.finding.kind === 'mod'"
					type="warning"
					:header="formatMessage(messages.found, { name: status.finding.name })"
				>
					<span v-if="status.finding.needs.length > 0">
						{{ formatMessage(messages.foundNeeds, { names: status.finding.needs.join(', ') }) }}
					</span>
				</Admonition>
				<Admonition
					v-else-if="status.finding.kind === 'not_mods'"
					type="info"
					:header="formatMessage(messages.notMods)"
				>
					{{ formatMessage(messages.notModsText) }}
				</Admonition>
				<Admonition v-else type="info" :header="formatMessage(messages.notFound)">
					{{ formatMessage(messages.notFoundText) }}
				</Admonition>
				<p class="m-0 text-secondary">{{ formatMessage(messages.restored) }}</p>
				<p v-if="turnedOff && status.finding.kind === 'mod'" class="m-0 text-brand">
					{{ formatMessage(messages.turnedOff, { name: status.finding.name }) }}
				</p>
				<div class="flex flex-wrap justify-end gap-2">
					<Button
						v-if="status.finding.kind === 'mod' && !turnedOff"
						:disabled="busy !== null"
						@click="turnOff(status.finding.path)"
					>
						<XIcon />
						{{ formatMessage(messages.turnOff, { name: status.finding.name }) }}
					</Button>
					<Button type="colored" color="brand" @click="modal?.hide()">
						<CheckIcon />
						{{ formatMessage(messages.done) }}
					</Button>
				</div>
			</template>

			<template v-else>
				<p class="m-0 font-semibold text-contrast">
					{{
						status.step === 0
							? formatMessage(messages.stepZero)
							: formatMessage(messages.step, {
									step: status.step + 1,
									on: status.turned_on,
									total: status.total,
									left: status.steps_left - 1,
								})
					}}
				</p>
				<p class="m-0 text-secondary">{{ formatMessage(messages.howTo) }}</p>
				<div class="flex flex-wrap justify-end gap-2">
					<Button :disabled="busy !== null" @click="stop">
						<SpinnerIcon v-if="busy === 'stop'" class="animate-spin" />
						{{ formatMessage(messages.stop) }}
					</Button>
					<Button :disabled="busy !== null || playing" @click="play">
						<SpinnerIcon v-if="busy === 'play'" class="animate-spin" />
						<PlayIcon v-else />
						{{ formatMessage(messages.play) }}
					</Button>
					<Button type="colored" color="red" :disabled="busy !== null" @click="answer(true)">
						<SpinnerIcon v-if="busy === 'crashed'" class="animate-spin" />
						{{ formatMessage(messages.crashed) }}
					</Button>
					<Button type="colored" color="green" :disabled="busy !== null" @click="answer(false)">
						<SpinnerIcon v-if="busy === 'worked'" class="animate-spin" />
						{{ formatMessage(messages.worked) }}
					</Button>
				</div>
			</template>
		</div>
	</NewModal>
</template>
