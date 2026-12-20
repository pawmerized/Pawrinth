<template>
	<NewModal ref="modal" :header="modalHeader" fade="danger" max-width="500px">
		<div class="flex flex-col gap-6">
			<Admonition
				class="shadow-none"
				type="critical"
				:header="formatMessage(messages.admonitionHeader)"
			>
				{{ admonitionBody }}
			</Admonition>

			<div v-if="instances.length > 0" class="flex min-w-0 flex-col gap-2">
				<span class="font-semibold text-contrast">
					{{ formatMessage(messages.instancesLabel, { count: instances.length }) }}
				</span>
				<ScrollFade class="flex max-h-[240px] flex-col gap-2" size="0.5rem">
					<div
						v-for="instance in instances"
						:key="instance.id"
						class="card-surface flex min-w-0 items-center gap-2.5 rounded-[20px] border-transparent bg-surface-2 p-3 shadow-none"
					>
						<Avatar
							:src="getInstanceIconUrl(instance.icon_path)"
							:tint-by="instance.id"
							size="40px"
							class="!rounded-xl"
							no-shadow
							pad-transparent-corners
						/>
						<div class="flex min-w-0 flex-col gap-1.5">
							<span class="min-w-0 truncate font-semibold text-contrast">
								{{ instance.name }}
							</span>
							<span class="truncate text-sm font-medium text-secondary">
								{{ formatLoader(formatMessage, loaderOf(instance)) }} {{ instance.game_version }}
							</span>
						</div>
					</div>
				</ScrollFade>
			</div>

			<div v-if="backups.count > 0" class="flex flex-col gap-1.5">
				<Checkbox
					v-model="deleteBackups"
					:label="
						formatMessage(messages.deleteBackups, {
							count: backups.count,
							size: formatBytes(backups.size, 1),
						})
					"
				/>
				<span class="text-sm text-secondary">{{ formatMessage(messages.keptBackups) }}</span>
			</div>
		</div>

		<template #actions>
			<div class="flex gap-2 justify-end">
				<Button type="outlined" @click="modal?.hide()">
					<XIcon />
					{{ formatMessage(commonMessages.cancelButton) }}
				</Button>
				<Button type="colored" color="red" @click="confirm">
					<TrashIcon />
					{{ deleteButtonLabel }}
				</Button>
			</div>
		</template>
	</NewModal>
</template>

<script setup lang="ts">
import { TrashIcon, XIcon } from '@modrinth/assets'
import {
	Admonition,
	Avatar,
	Button,
	Checkbox,
	commonMessages,
	defineMessages,
	formatLoader,
	NewModal,
	ScrollFade,
	useFormatBytes,
	useVIntl,
} from '@modrinth/ui'
import { computed, nextTick, ref } from 'vue'

import { useInstanceLoader } from '@/features/plus-horizon/instance-loader'
import { getInstanceIconUrl } from '@/helpers/instance'
import { plus_world_backups_list } from '@/helpers/plus'
import type { GameInstance } from '@/helpers/types'

const { formatMessage } = useVIntl()
const formatBytes = useFormatBytes()
const loaderOf = useInstanceLoader()

const messages = defineMessages({
	header: {
		id: 'app.instance.confirm-delete.header',
		defaultMessage: 'Delete instance',
	},
	bulkHeader: {
		id: 'app.instance.confirm-delete.bulk-header',
		defaultMessage: 'Delete {count} instances',
	},
	admonitionHeader: {
		id: 'app.instance.confirm-delete.admonition-header',
		defaultMessage: 'This action cannot be undone',
	},
	admonitionBody: {
		id: 'app.instance.confirm-delete.admonition-body',
		defaultMessage:
			'All data for your instance will be permanently deleted, including your worlds, configs, and all installed content.',
	},
	bulkAdmonitionBody: {
		id: 'app.instance.confirm-delete.bulk-admonition-body',
		defaultMessage:
			'All data for these {count} instances will be permanently deleted, including their worlds, configs, and all installed content.',
	},
	instancesLabel: {
		id: 'app.instance.confirm-delete.instances-label',
		defaultMessage: '{count, plural, one {Instance} other {Instances ({count})}}',
	},
	deleteButton: {
		id: 'app.instance.confirm-delete.delete-button',
		defaultMessage: 'Delete instance',
	},
	bulkDeleteButton: {
		id: 'app.instance.confirm-delete.bulk-delete-button',
		defaultMessage: 'Delete {count} instances',
	},
	deleteBackups: {
		id: 'plus.world-backups.delete-with-instance',
		defaultMessage:
			'Also delete {count, plural, one {# world backup} other {# world backups}} ({size})',
	},
	keptBackups: {
		id: 'plus.world-backups.kept-after-delete',
		defaultMessage:
			'Otherwise they stay as .zip files in the world-backups folder of Pawrinth’s data folder. Pawrinth won’t list them any more.',
	},
})

const props = withDefaults(defineProps<{ instances?: GameInstance[] }>(), {
	instances: () => [],
})
const instances = computed(() => props.instances)
const count = computed(() => instances.value.length || 1)

const emit = defineEmits<{
	(e: 'delete', deleteBackups: boolean): void
}>()

const deleteBackups = ref(false)
const backups = ref({ count: 0, size: 0 })
let timesShown = 0

const modal = ref<InstanceType<typeof NewModal>>()
const modalHeader = computed(() =>
	count.value === 1
		? formatMessage(messages.header)
		: formatMessage(messages.bulkHeader, { count: count.value }),
)
const admonitionBody = computed(() =>
	count.value === 1
		? formatMessage(messages.admonitionBody)
		: formatMessage(messages.bulkAdmonitionBody, { count: count.value }),
)
const deleteButtonLabel = computed(() =>
	count.value === 1
		? formatMessage(messages.deleteButton)
		: formatMessage(messages.bulkDeleteButton, { count: count.value }),
)

async function show() {
	const shown = ++timesShown
	deleteBackups.value = false
	backups.value = { count: 0, size: 0 }
	modal.value?.show()
	// The instances often change right before this opens.
	await nextTick()
	const lists = await Promise.all(
		instances.value.map(({ id }) => plus_world_backups_list(id).catch(() => null)),
	)
	if (shown !== timesShown) return
	const found = lists.flatMap((list) => list?.worlds.flatMap((world) => world.backups) ?? [])
	backups.value = {
		count: found.length,
		size: found.reduce((total, backup) => total + backup.size, 0),
	}
}

function confirm() {
	modal.value?.hide()
	emit('delete', deleteBackups.value)
}

defineExpose({
	show,
})
</script>
