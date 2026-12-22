<script setup lang="ts">
import {
	CheckIcon,
	FolderOpenIcon,
	PlayIcon,
	SendIcon,
	SpinnerIcon,
	StopCircleIcon,
	XIcon,
} from '@modrinth/assets'
import {
	Admonition,
	Button,
	defineMessages,
	injectNotificationManager,
	Input,
	NewModal,
	useVIntl,
} from '@modrinth/ui'
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'

import {
	plus_server_console_accept_eula,
	plus_server_console_force_stop,
	plus_server_console_send,
	plus_server_console_start,
	plus_server_console_status,
	type ServerConsoleStatus,
} from '@/helpers/plus'
import { openPath } from '@/helpers/utils'

import { serverConsoleFor } from './server-console'

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()

const POLL_MS = 1000
const MAX_SHOWN = 2000

const modal = ref<InstanceType<typeof NewModal> | null>(null)
const output = ref<HTMLElement | null>(null)
const status = ref<ServerConsoleStatus | null>(null)
const lines = ref<string[]>([])
const command = ref('')
const busy = ref(false)
let next = 0
let timer: ReturnType<typeof setTimeout> | null = null

const messages = defineMessages({
	title: { id: 'plus.server-console.title', defaultMessage: '{name} server' },
	noPack: {
		id: 'plus.server-console.no-pack',
		defaultMessage:
			'Make a server pack for this instance first, from its menu. The console runs the last one made.',
	},
	eulaHeader: {
		id: 'plus.server-console.eula-header',
		defaultMessage: 'The Minecraft EULA',
	},
	eulaText: {
		id: 'plus.server-console.eula-text',
		defaultMessage:
			'Mojang only lets a server run once its owner agrees to the Minecraft End User License Agreement.',
	},
	eulaRead: { id: 'plus.server-console.eula-read', defaultMessage: 'Read the EULA' },
	eulaAgree: { id: 'plus.server-console.eula-agree', defaultMessage: 'I agree' },
	start: { id: 'plus.server-console.start', defaultMessage: 'Start' },
	stop: { id: 'plus.server-console.stop', defaultMessage: 'Stop' },
	forceStop: { id: 'plus.server-console.force-stop', defaultMessage: 'Force stop' },
	openFolder: { id: 'plus.server-console.open-folder', defaultMessage: 'Open folder' },
	command: {
		id: 'plus.server-console.command',
		defaultMessage: 'Type a server command, such as list or op Steve',
	},
	send: { id: 'plus.server-console.send', defaultMessage: 'Send' },
	keepsRunning: {
		id: 'plus.server-console.keeps-running',
		defaultMessage: 'Closing this window leaves the server running.',
	},
})

async function poll(): Promise<void> {
	const current = serverConsoleFor.value
	if (!current) return
	try {
		const fresh = await plus_server_console_status(current.id, next)
		if (serverConsoleFor.value?.id !== current.id) return
		if (fresh.next < next) lines.value = []
		status.value = fresh
		next = fresh.next
		if (fresh.lines.length > 0) {
			const box = output.value
			const atBottom = !box || box.scrollHeight - box.scrollTop - box.clientHeight < 24
			lines.value = [...lines.value, ...fresh.lines].slice(-MAX_SHOWN)
			if (atBottom) {
				await nextTick()
				output.value?.scrollTo({ top: output.value.scrollHeight })
			}
		}
	} catch (error) {
		console.warn("Couldn't read the server console", error)
	}
	timer = setTimeout(poll, POLL_MS)
}

function stopPolling(): void {
	if (timer) clearTimeout(timer)
	timer = null
}

watch(serverConsoleFor, (current) => {
	stopPolling()
	status.value = null
	lines.value = []
	next = 0
	if (!current) return
	modal.value?.show()
	void poll()
})

onBeforeUnmount(stopPolling)

function onHide(): void {
	stopPolling()
	serverConsoleFor.value = null
}

async function act(action: (id: string) => Promise<void>): Promise<void> {
	const current = serverConsoleFor.value
	if (!current) return
	busy.value = true
	try {
		await action(current.id)
		stopPolling()
		await poll()
	} catch (error) {
		handleError(error as Error)
	} finally {
		busy.value = false
	}
}

const agree = () => act(plus_server_console_accept_eula)
const start = () => act(plus_server_console_start)
const stop = () => act((id) => plus_server_console_send(id, 'stop'))
const forceStop = () => act(plus_server_console_force_stop)

async function send(): Promise<void> {
	const line = command.value.trim()
	if (!line) return
	command.value = ''
	await act((id) => plus_server_console_send(id, line))
}
</script>

<template>
	<NewModal
		ref="modal"
		:header="formatMessage(messages.title, { name: serverConsoleFor?.name ?? '' })"
		max-width="900px"
		:on-hide="onHide"
	>
		<div v-if="status" class="flex w-[min(820px,80vw)] flex-col gap-3">
			<p v-if="!status.folder" class="m-0 text-secondary">{{ formatMessage(messages.noPack) }}</p>
			<template v-else>
				<Admonition
					v-if="status.needs_eula"
					type="info"
					:header="formatMessage(messages.eulaHeader)"
				>
					<div class="flex flex-col gap-2">
						<span>{{ formatMessage(messages.eulaText) }}</span>
						<div class="flex flex-wrap items-center gap-3">
							<a
								href="https://aka.ms/MinecraftEULA"
								target="_blank"
								rel="noopener noreferrer"
								class="text-link"
							>
								{{ formatMessage(messages.eulaRead) }}
							</a>
							<Button type="colored" color="brand" :disabled="busy" @click="agree">
								<CheckIcon />
								{{ formatMessage(messages.eulaAgree) }}
							</Button>
						</div>
					</div>
				</Admonition>

				<pre
					ref="output"
					class="m-0 h-[35vh] min-h-48 overflow-auto whitespace-pre-wrap break-words rounded-xl bg-surface-2 p-3 font-mono text-xs text-primary"
					>{{ lines.join('\n') }}</pre
				>

				<form class="flex gap-2" @submit.prevent="send">
					<Input
						v-model="command"
						:placeholder="formatMessage(messages.command)"
						:disabled="!status.running"
						:spellcheck="false"
						wrapper-class="flex-1"
					/>
					<Button :disabled="!status.running || busy || !command.trim()" @click="send">
						<SendIcon />
						{{ formatMessage(messages.send) }}
					</Button>
				</form>

				<div class="flex flex-wrap items-center justify-between gap-2">
					<span class="text-sm text-secondary">
						<template v-if="status.running">{{ formatMessage(messages.keepsRunning) }}</template>
					</span>
					<div class="flex flex-wrap gap-2">
						<Button @click="openPath(status.folder)">
							<FolderOpenIcon />
							{{ formatMessage(messages.openFolder) }}
						</Button>
						<template v-if="status.running">
							<Button type="outlined" color="red" :disabled="busy" @click="forceStop">
								<XIcon />
								{{ formatMessage(messages.forceStop) }}
							</Button>
							<Button type="colored" color="red" :disabled="busy" @click="stop">
								<StopCircleIcon />
								{{ formatMessage(messages.stop) }}
							</Button>
						</template>
						<Button
							v-else
							type="colored"
							color="brand"
							:disabled="busy || status.needs_eula"
							@click="start"
						>
							<SpinnerIcon v-if="busy" class="animate-spin" />
							<PlayIcon v-else />
							{{ formatMessage(messages.start) }}
						</Button>
					</div>
				</div>
			</template>
		</div>
	</NewModal>
</template>
