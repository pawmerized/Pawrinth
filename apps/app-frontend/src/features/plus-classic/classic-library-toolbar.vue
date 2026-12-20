<script setup lang="ts">
import { PlusIcon, SquarePlusIcon } from '@modrinth/assets'
import {
	Button,
	commonMessages,
	defineMessages,
	groupingMessages,
	ListToolbar,
	useVIntl,
} from '@modrinth/ui'

import { injectInstanceCreation } from '@/features/instances/instance-creation-context'
import GroupMenu from '@/features/library/pages/library-page/components/library-toolbar/group-menu.vue'
import SortMenu from '@/features/library/pages/library-page/components/library-toolbar/sort-menu.vue'
import { useLibraryFilterCategories } from '@/features/library/pages/library-page/components/library-toolbar/use-library-filter-categories'
import {
	injectLibraryActions,
	injectLibrarySelection,
	injectLibraryView,
} from '@/features/library/pages/library-page/library-context'

const { search, filters, tabInstances } = injectLibraryView()
const { selectedInstanceIds } = injectLibrarySelection()
const { openNewGroupModal } = injectLibraryActions()
const instanceCreation = injectInstanceCreation()
const filterCategories = useLibraryFilterCategories()
const { formatMessage } = useVIntl()

const messages = defineMessages({
	search: { id: 'app.library.search.label', defaultMessage: 'Search instances' },
})
</script>

<template>
	<ListToolbar
		v-if="tabInstances.length > 0"
		v-model:search="search"
		v-model:filters="filters"
		:search-placeholder="formatMessage(messages.search)"
		:filter-categories="filterCategories"
		filters-shown
	>
		<template #actions>
			<Button type="outlined" size="lg" @click="openNewGroupModal(selectedInstanceIds, $event)">
				<SquarePlusIcon aria-hidden="true" />
				{{ formatMessage(groupingMessages.newGroup) }}
			</Button>
			<Button type="colored" color="brand" size="lg" @click="instanceCreation.showCreationModal()">
				<PlusIcon aria-hidden="true" />
				{{ formatMessage(commonMessages.newInstanceButton) }}
			</Button>
		</template>
		<template #filters-start>
			<SortMenu />
			<GroupMenu />
			<div class="mx-2 h-6 w-px bg-surface-5" />
		</template>
	</ListToolbar>
</template>
