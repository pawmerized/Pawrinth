<script setup lang="ts">
import { CompassIcon, DownloadIcon, FolderOpenIcon, RefreshCwIcon } from '@modrinth/assets'
import { computed } from 'vue'

import { Button } from '#ui/components/base/buttons'
import type {
	DropdownFilterBarCategory,
	DropdownFilterBarQuickFilter,
} from '#ui/components/base/DropdownFilterBar.vue'
import FilterPills, { type FilterPillOption } from '#ui/components/base/FilterPills.vue'
import ListToolbar from '#ui/components/base/ListToolbar.vue'
import { defineMessages, useVIntl } from '#ui/composables/i18n'
import { commonMessages, commonProjectTypeCategoryMessages } from '#ui/utils/common-messages'

import type { ContentSortField, ContentSortMode } from '../composables/content-sort'
import type { ContentMetadataFilterValue } from '../composables/use-content-metadata-filters'
import type { ContentType } from '../types'
import ContentSortMenu from './ContentSortMenu.vue'

const props = defineProps<{
	searchPlaceholder: string
	presentTypes: ContentType[]
	addDisabled: boolean
	addTooltip?: string
	showUpdateAll: boolean
	refreshing: boolean
	operating: boolean
	busyTooltip?: string
	filterCategories: DropdownFilterBarCategory[]
	quickFilters: DropdownFilterBarQuickFilter[]
	sortFields: ContentSortField[]
}>()

const search = defineModel<string>('search', { required: true })
const types = defineModel<ContentType[]>('types', { required: true })
const filters = defineModel<ContentMetadataFilterValue>('filters', { required: true })
const sort = defineModel<ContentSortMode>('sort', { required: true })

const emit = defineEmits<{
	browse: []
	upload: []
	updateAll: []
	prefetchUpdateAll: []
	refresh: []
}>()

const { formatMessage } = useVIntl()

const messages = defineMessages({
	browseContent: {
		id: 'content.page-layout.empty.browse-content',
		defaultMessage: 'Browse content',
	},
	updateAll: {
		id: 'content.page-layout.update-all',
		defaultMessage: 'Update all',
	},
})

const typeOptions = computed<FilterPillOption[]>(() =>
	props.presentTypes.map((type) => ({
		id: type,
		label: formatMessage(commonProjectTypeCategoryMessages[type]),
	})),
)
</script>

<template>
	<ListToolbar
		v-model:search="search"
		v-model:filters="filters"
		:search-placeholder="searchPlaceholder"
		:filter-categories="filterCategories"
		:quick-filters="quickFilters"
		filters-shown
	>
		<template #actions>
			<slot name="page-actions" />
			<Button
				v-tooltip="addTooltip"
				type="outlined"
				size="lg"
				:disabled="addDisabled"
				@click="emit('upload')"
			>
				<FolderOpenIcon aria-hidden="true" />
				{{ formatMessage(commonMessages.uploadFilesButton) }}
			</Button>
			<Button
				v-tooltip="addTooltip"
				type="colored"
				color="brand"
				size="lg"
				:disabled="addDisabled"
				@click="emit('browse')"
			>
				<CompassIcon aria-hidden="true" />
				{{ formatMessage(messages.browseContent) }}
			</Button>
		</template>
		<template #filters-start>
			<ContentSortMenu v-model="sort" :fields="sortFields" />
			<div class="h-6 w-px shrink-0 bg-surface-5" />
			<FilterPills
				:model-value="types"
				:options="typeOptions"
				@update:model-value="types = $event as ContentType[]"
			>
				<template #all>{{ formatMessage(commonMessages.allProjectType) }}</template>
			</FilterPills>
			<div class="h-6 w-px shrink-0 bg-surface-5" />
		</template>
		<template #filters-end>
			<div class="ml-auto flex shrink-0 items-center gap-2">
				<Button
					v-if="showUpdateAll"
					v-tooltip="operating ? busyTooltip : undefined"
					type="quiet"
					color="green"
					:disabled="operating"
					@click="emit('updateAll')"
					@mouseenter="emit('prefetchUpdateAll')"
					@focus="emit('prefetchUpdateAll')"
				>
					<DownloadIcon aria-hidden="true" />
					{{ formatMessage(messages.updateAll) }}
				</Button>
				<Button
					v-tooltip="operating ? busyTooltip : undefined"
					type="quiet"
					:disabled="refreshing || operating"
					@click="emit('refresh')"
				>
					<RefreshCwIcon :class="{ 'animate-spin': refreshing }" aria-hidden="true" />
					{{ formatMessage(commonMessages.refreshButton) }}
				</Button>
			</div>
		</template>
	</ListToolbar>
</template>
