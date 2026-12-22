<script setup lang="ts">
import { FolderOpenIcon, SpinnerIcon, TrashIcon, UndoIcon } from '@modrinth/assets'
import {
	Button,
	defineMessages,
	injectNotificationManager,
	useFormatBytes,
	useVIntl,
} from '@modrinth/ui'
import { open } from '@tauri-apps/plugin-dialog'
import { computed, onMounted, ref } from 'vue'

import {
	plus_storage_clean,
	plus_storage_report,
	plus_world_backups_move,
	type StorageCleanup,
	type StorageReport,
} from '@/helpers/plus'
import { openPath } from '@/helpers/utils'

const { formatMessage } = useVIntl()
const { handleError, addNotification } = injectNotificationManager()
const formatBytes = useFormatBytes()

const report = ref<StorageReport | null>(null)
const busy = ref<StorageCleanup | 'move' | null>(null)

const messages = defineMessages({
	title: { id: 'plus.storage.title', defaultMessage: 'Storage' },
	intro: {
		id: 'plus.storage.intro',
		defaultMessage:
			'What Pawrinth keeps on this PC. Mods used by several instances are counted in each of them.',
	},
	measuring: { id: 'plus.storage.measuring', defaultMessage: 'Measuring folders…' },
	instances: { id: 'plus.storage.instances', defaultMessage: 'Instances' },
	gameFiles: {
		id: 'plus.storage.game-files',
		defaultMessage: 'Minecraft versions, libraries and assets',
	},
	java: { id: 'plus.storage.java', defaultMessage: 'Java' },
	downloads: {
		id: 'plus.storage.downloads',
		defaultMessage: 'Downloaded content kept for your instances',
	},
	backups: { id: 'plus.storage.backups', defaultMessage: 'World backups' },
	cleanTitle: { id: 'plus.storage.clean', defaultMessage: 'Free up space' },
	orphaned: {
		id: 'plus.storage.orphaned',
		defaultMessage: 'Backups of instances you deleted ({size})',
	},
	orphanedDescription: {
		id: 'plus.storage.orphaned.description',
		defaultMessage: "Pawrinth doesn't list these any more, because their instance is gone.",
	},
	oldLogs: {
		id: 'plus.storage.old-logs',
		defaultMessage: 'Game logs and crash reports older than a week ({size})',
	},
	oldLogsDescription: {
		id: 'plus.storage.old-logs.description',
		defaultMessage: 'Crash help only reads recent ones.',
	},
	delete: { id: 'plus.storage.delete', defaultMessage: 'Delete' },
	freed: { id: 'plus.storage.freed', defaultMessage: 'Freed {size}.' },
	folderTitle: { id: 'plus.storage.folder', defaultMessage: 'World backups folder' },
	folderDescription: {
		id: 'plus.storage.folder.description',
		defaultMessage:
			'Backups on another drive, or in a OneDrive folder, survive if this drive fails. Existing backups move with the folder.',
	},
	choose: { id: 'plus.storage.folder.choose', defaultMessage: 'Choose folder' },
	useDefault: { id: 'plus.storage.folder.default', defaultMessage: "Use Pawrinth's data folder" },
	open: { id: 'plus.storage.folder.open', defaultMessage: 'Open' },
	moving: { id: 'plus.storage.folder.moving', defaultMessage: 'Moving backups…' },
	moved: { id: 'plus.storage.folder.moved', defaultMessage: 'World backups are now in {folder}.' },
})

const totals = computed(() => {
	const value = report.value
	if (!value) return []
	return [
		{
			label: messages.instances,
			bytes: value.instances.reduce((sum, item) => sum + item.bytes, 0),
		},
		{ label: messages.gameFiles, bytes: value.game_files },
		{ label: messages.java, bytes: value.java },
		{ label: messages.downloads, bytes: value.downloads },
		{ label: messages.backups, bytes: value.world_backups },
	]
})

async function load(): Promise<void> {
	try {
		report.value = await plus_storage_report()
	} catch (error) {
		handleError(error as Error)
	}
}

async function clean(cleanup: StorageCleanup): Promise<void> {
	busy.value = cleanup
	try {
		const freed = await plus_storage_clean(cleanup)
		addNotification({
			type: 'success',
			title: formatMessage(messages.freed, { size: formatBytes(freed, 1) }),
		})
		await load()
	} catch (error) {
		handleError(error as Error)
	} finally {
		busy.value = null
	}
}

async function moveBackups(folder: string | null): Promise<void> {
	busy.value = 'move'
	try {
		const now = await plus_world_backups_move(folder)
		addNotification({ type: 'success', title: formatMessage(messages.moved, { folder: now }) })
		await load()
	} catch (error) {
		handleError(error as Error)
	} finally {
		busy.value = null
	}
}

async function chooseFolder(): Promise<void> {
	const folder = await open({ directory: true, multiple: false })
	if (typeof folder === 'string') await moveBackups(folder)
}

onMounted(load)
</script>

<template>
	<section>
		<h2 class="m-0 text-xl font-semibold text-contrast">{{ formatMessage(messages.title) }}</h2>
		<p class="m-0 mt-1">{{ formatMessage(messages.intro) }}</p>

		<div v-if="!report" class="mt-4 flex items-center gap-2 text-secondary">
			<SpinnerIcon class="animate-spin" aria-hidden="true" />
			{{ formatMessage(messages.measuring) }}
		</div>
		<template v-else>
			<ul class="m-0 mt-4 flex list-none flex-col gap-1 p-0">
				<li v-for="total in totals" :key="total.label.id" class="flex justify-between gap-4">
					<span>{{ formatMessage(total.label) }}</span>
					<span class="text-contrast">{{ formatBytes(total.bytes, 1) }}</span>
				</li>
			</ul>

			<h3 class="m-0 mt-6 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.instances) }}
			</h3>
			<ul class="m-0 mt-2 flex list-none flex-col gap-1 p-0">
				<li
					v-for="instance in report.instances"
					:key="instance.id"
					class="flex justify-between gap-4"
				>
					<span class="truncate">{{ instance.name }}</span>
					<span class="shrink-0 text-contrast">{{ formatBytes(instance.bytes, 1) }}</span>
				</li>
			</ul>

			<h3 class="m-0 mt-6 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.cleanTitle) }}
			</h3>
			<div class="mt-2 flex flex-col gap-4">
				<div v-if="!report.backups_folder_chosen" class="flex items-center justify-between gap-4">
					<div>
						<p class="m-0 text-contrast">
							{{
								formatMessage(messages.orphaned, { size: formatBytes(report.orphaned_backups, 1) })
							}}
						</p>
						<p class="m-0 mt-1 text-secondary">{{ formatMessage(messages.orphanedDescription) }}</p>
					</div>
					<Button
						:disabled="busy !== null || report.orphaned_backups === 0"
						@click="clean('orphaned_backups')"
					>
						<SpinnerIcon v-if="busy === 'orphaned_backups'" class="animate-spin" />
						<TrashIcon v-else />
						{{ formatMessage(messages.delete) }}
					</Button>
				</div>
				<div class="flex items-center justify-between gap-4">
					<div>
						<p class="m-0 text-contrast">
							{{ formatMessage(messages.oldLogs, { size: formatBytes(report.old_logs, 1) }) }}
						</p>
						<p class="m-0 mt-1 text-secondary">{{ formatMessage(messages.oldLogsDescription) }}</p>
					</div>
					<Button :disabled="busy !== null || report.old_logs === 0" @click="clean('old_logs')">
						<SpinnerIcon v-if="busy === 'old_logs'" class="animate-spin" />
						<TrashIcon v-else />
						{{ formatMessage(messages.delete) }}
					</Button>
				</div>
			</div>

			<h3 class="m-0 mt-6 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.folderTitle) }}
			</h3>
			<p class="m-0 mt-1">{{ formatMessage(messages.folderDescription) }}</p>
			<p class="m-0 mt-2 break-all text-secondary">{{ report.backups_folder }}</p>
			<div class="mt-3 flex flex-wrap gap-2">
				<Button :disabled="busy !== null" @click="chooseFolder">
					<SpinnerIcon v-if="busy === 'move'" class="animate-spin" />
					<FolderOpenIcon v-else />
					{{ formatMessage(busy === 'move' ? messages.moving : messages.choose) }}
				</Button>
				<Button
					v-if="report.backups_folder_chosen"
					:disabled="busy !== null"
					@click="moveBackups(null)"
				>
					<UndoIcon />
					{{ formatMessage(messages.useDefault) }}
				</Button>
				<Button :disabled="busy !== null" @click="openPath(report.backups_folder)">
					{{ formatMessage(messages.open) }}
				</Button>
			</div>
		</template>
	</section>
</template>
