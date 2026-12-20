<script setup lang="ts">
import { CheckIcon, ExternalIcon, FolderOpenIcon, SpinnerIcon } from '@modrinth/assets'
import { Button, defineMessages, NewModal, useVIntl } from '@modrinth/ui'
import { open } from '@tauri-apps/plugin-dialog'
import { openUrl } from '@tauri-apps/plugin-opener'
import { onUnmounted, ref, watch } from 'vue'

import { plus_cf_find_download, plus_cf_install_downloaded } from '@/helpers/plus'

import { errorText } from './project-adapter'
import {
	closeWebsiteDownloads,
	type WebsiteDownload,
	websiteDownloadRequest,
} from './website-downloads'

/** How often the Downloads folder is checked while the dialog is open. */
const CHECK_EVERY_MS = 1500

type Row = {
	item: WebsiteDownload
	status: 'waiting' | 'adding' | 'added' | 'failed'
	error: string | null
}

const { formatMessage } = useVIntl()

const messages = defineMessages({
	title: { id: 'plus.curseforge.website.title', defaultMessage: 'Download from CurseForge' },
	intro: {
		id: 'plus.curseforge.website.intro',
		defaultMessage:
			"{count, plural, one {This file's author only allows} other {The authors of these files only allow}} downloads from CurseForge's website. Download {count, plural, one {it} other {each one}} there, and Pawrinth adds {count, plural, one {it} other {them}} from your Downloads folder once it has checked {count, plural, one {it's} other {they're}} the right {count, plural, one {file} other {files}}.",
	},
	keep: {
		id: 'plus.curseforge.website.keep',
		defaultMessage: 'If your browser asks whether to keep a file, choose Keep.',
	},
	waiting: {
		id: 'plus.curseforge.website.waiting',
		defaultMessage: 'Waiting for it in your Downloads folder',
	},
	adding: { id: 'plus.curseforge.website.adding', defaultMessage: 'Adding it' },
	added: { id: 'plus.curseforge.website.added', defaultMessage: 'Added' },
	openPage: { id: 'plus.curseforge.website.open-page', defaultMessage: 'Download page' },
	choose: { id: 'plus.curseforge.website.choose', defaultMessage: 'Choose file' },
})

const modal = ref<InstanceType<typeof NewModal> | null>(null)
const rows = ref<Row[]>([])
let timer: ReturnType<typeof setInterval> | null = null
let checking = false

watch(websiteDownloadRequest, (request, previous) => {
	stopChecking()
	previous?.finish(rows.value.filter((row) => row.status !== 'added').map((row) => row.item))
	if (!request) {
		modal.value?.hide()
		return
	}
	rows.value = request.items.map((item) => ({ item, status: 'waiting', error: null }))
	modal.value?.show()
	if (rows.value.length === 1) openPage(rows.value[0])
	timer = setInterval(() => void checkDownloads(), CHECK_EVERY_MS)
})

onUnmounted(stopChecking)

function stopChecking() {
	if (timer) clearInterval(timer)
	timer = null
}

function onHide() {
	stopChecking()
	closeWebsiteDownloads()
}

async function checkDownloads() {
	if (checking) return
	checking = true
	try {
		for (const row of rows.value) {
			if (row.status !== 'waiting') continue
			const path = await plus_cf_find_download(row.item.fileName, row.item.fileLength).catch(
				() => null,
			)
			if (path && row.status === 'waiting') await add(row, path)
		}
	} finally {
		checking = false
	}
}

async function add(row: Row, path: string) {
	row.status = 'adding'
	row.error = null
	try {
		await plus_cf_install_downloaded(
			row.item.instanceId,
			row.item.projectId,
			row.item.fileId,
			path,
			row.item.replacePath ?? null,
		)
		row.status = 'added'
	} catch (error) {
		row.status = 'failed'
		row.error = errorText(error)
	}
	if (rows.value.every((item) => item.status === 'added')) closeWebsiteDownloads()
}

function openPage(row: Row) {
	if (row.item.page) void openUrl(row.item.page)
	if (row.status === 'failed') row.status = 'waiting'
}

async function choose(row: Row) {
	const extension = row.item.fileName.split('.').pop()
	const path = await open({
		multiple: false,
		directory: false,
		filters: extension ? [{ name: row.item.fileName, extensions: [extension] }] : [],
	})
	if (typeof path === 'string') await add(row, path)
}

function statusText(row: Row): string {
	if (row.status === 'failed') return row.error ?? ''
	return formatMessage(messages[row.status])
}
</script>

<template>
	<NewModal ref="modal" :header="formatMessage(messages.title)" max-width="560px" :on-hide="onHide">
		<div class="flex flex-col gap-3">
			<p class="m-0 text-secondary">
				{{ formatMessage(messages.intro, { count: rows.length }) }}
				{{ formatMessage(messages.keep) }}
			</p>
			<ul class="m-0 flex max-h-72 list-none flex-col gap-1 overflow-y-auto p-0">
				<li
					v-for="row in rows"
					:key="row.item.fileId"
					class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 rounded-xl bg-surface-2 px-3 py-2"
				>
					<div class="flex min-w-0 flex-1 basis-64 flex-col">
						<span class="truncate font-semibold text-contrast">{{ row.item.name }}</span>
						<span class="truncate text-sm text-secondary">{{ row.item.fileName }}</span>
						<span class="text-sm" :class="row.status === 'failed' ? 'text-red' : 'text-secondary'">
							{{ statusText(row) }}
						</span>
					</div>
					<CheckIcon v-if="row.status === 'added'" class="shrink-0 text-green" aria-hidden="true" />
					<SpinnerIcon
						v-else-if="row.status === 'adding'"
						class="shrink-0 animate-spin"
						aria-hidden="true"
					/>
					<div v-else class="flex shrink-0 items-center gap-2">
						<Button v-if="row.item.page" @click="openPage(row)">
							<ExternalIcon aria-hidden="true" />
							{{ formatMessage(messages.openPage) }}
						</Button>
						<Button @click="choose(row)">
							<FolderOpenIcon aria-hidden="true" />
							{{ formatMessage(messages.choose) }}
						</Button>
					</div>
				</li>
			</ul>
		</div>
	</NewModal>
</template>
