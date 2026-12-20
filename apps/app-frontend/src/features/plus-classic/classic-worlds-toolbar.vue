<script setup lang="ts">
import { CompassIcon, DatabaseBackupIcon, PlusIcon, RefreshCwIcon } from '@modrinth/assets'
import {
	Button,
	commonMessages,
	defineMessages,
	type FilterPillOption,
	FilterPills,
	ListToolbar,
	useVIntl,
} from '@modrinth/ui'

import { quickplayMessages } from '@/features/instances/pages/quickplay-page/messages'

defineProps<{
	worldCount: number
	filterOptions: FilterPillOption[]
	refreshing: boolean
}>()

const search = defineModel<string>('search', { required: true })
const filters = defineModel<string[]>('filters', { required: true })

const emit = defineEmits<{
	addServer: [event: MouseEvent]
	browseServers: []
	worldBackups: [event: MouseEvent]
	refresh: []
}>()

const { formatMessage } = useVIntl()

const messages = defineMessages({
	searchPlaceholder: {
		id: 'app.instance.worlds.search-worlds-placeholder',
		defaultMessage: 'Search {count, number} worlds...',
	},
})
</script>

<template>
	<ListToolbar
		v-model:search="search"
		:search-placeholder="formatMessage(messages.searchPlaceholder, { count: worldCount })"
		filters-shown
	>
		<template #actions>
			<Button type="outlined" size="lg" @click="emit('worldBackups', $event)">
				<DatabaseBackupIcon aria-hidden="true" />
				{{ formatMessage(quickplayMessages.worldBackups) }}
			</Button>
			<Button type="outlined" size="lg" @click="emit('addServer', $event)">
				<PlusIcon aria-hidden="true" />
				{{ formatMessage(quickplayMessages.addServer) }}
			</Button>
			<Button type="colored" color="brand" size="lg" @click="emit('browseServers')">
				<CompassIcon aria-hidden="true" />
				{{ formatMessage(quickplayMessages.browseServers) }}
			</Button>
		</template>
		<template #filters>
			<FilterPills v-model="filters" :options="filterOptions">
				<template #all>{{ formatMessage(commonMessages.allProjectType) }}</template>
			</FilterPills>
			<Button type="quiet" class="ml-auto" :disabled="refreshing" @click="emit('refresh')">
				<RefreshCwIcon :class="{ 'animate-spin': refreshing }" aria-hidden="true" />
				{{ formatMessage(commonMessages.refreshButton) }}
			</Button>
		</template>
	</ListToolbar>
</template>
