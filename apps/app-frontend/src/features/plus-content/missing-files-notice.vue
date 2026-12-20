<script setup lang="ts">
import { DownloadIcon } from '@modrinth/assets'
import { Admonition, Button, defineMessages, NewModal, useVIntl } from '@modrinth/ui'
import { computed, ref } from 'vue'

import MissingFilesList from '@/features/plus-curseforge/missing-files-list.vue'
import {
	missingDownload,
	requestWebsiteDownloads,
} from '@/features/plus-curseforge/website-downloads'
import type { CfPackInfo } from '@/helpers/plus'

const props = defineProps<{ pack: CfPackInfo }>()
const emit = defineEmits<{ changed: [] }>()

const { formatMessage } = useVIntl()
const messages = defineMessages({
	header: {
		id: 'plus.content.curseforge-pack.missing.header',
		defaultMessage: 'Some modpack files are missing',
	},
	text: {
		id: 'plus.content.curseforge-pack.missing.text',
		defaultMessage:
			"{count, plural, one {# file} other {# files}} from this CurseForge modpack couldn't be downloaded through Pawrinth, so the pack may not work properly.",
	},
	show: {
		id: 'plus.content.curseforge-pack.missing.show',
		defaultMessage: 'Show files',
	},
	modalText: {
		id: 'plus.content.curseforge-pack.missing.modal',
		defaultMessage:
			"Files that CurseForge's website still offers can be added here: Download from CurseForge opens their pages and adds each one once your browser has saved it.",
	},
	download: {
		id: 'plus.content.curseforge-pack.missing.download',
		defaultMessage: 'Download from CurseForge',
	},
})

const modal = ref<InstanceType<typeof NewModal> | null>(null)
const downloads = computed(() =>
	props.pack.missing.flatMap((file) => missingDownload(props.pack.instance_id, file) ?? []),
)

async function download() {
	modal.value?.hide()
	await requestWebsiteDownloads(downloads.value)
	emit('changed')
}
</script>

<template>
	<Admonition type="warning" :header="formatMessage(messages.header)" inline-actions>
		{{ formatMessage(messages.text, { count: pack.missing.length }) }}
		<template #actions>
			<Button @click="modal?.show()">{{ formatMessage(messages.show) }}</Button>
		</template>
	</Admonition>
	<NewModal ref="modal" :header="formatMessage(messages.header)" max-width="560px">
		<div class="flex flex-col gap-3">
			<p class="m-0 text-secondary">{{ formatMessage(messages.modalText) }}</p>
			<MissingFilesList :files="pack.missing" />
			<div v-if="downloads.length > 0" class="flex justify-end">
				<Button color="brand" @click="download">
					<DownloadIcon aria-hidden="true" />
					{{ formatMessage(messages.download) }}
				</Button>
			</div>
		</div>
	</NewModal>
</template>
