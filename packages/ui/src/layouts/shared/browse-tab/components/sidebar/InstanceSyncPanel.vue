<script setup lang="ts">
import { LockOpenIcon, RefreshCwIcon } from '@modrinth/assets'

import { Button } from '#ui/components/base/buttons'

import { injectBrowseFilters } from '../../providers/browse-filters'

const { instanceSync: sync } = injectBrowseFilters()
</script>

<template>
	<div v-if="sync">
		<div
			class="flex flex-col gap-2 rounded-2xl border-2 border-dashed border-divider p-3 text-secondary"
		>
			<p class="m-0 font-bold text-primary">{{ sync.title }}</p>
			<p class="m-0 text-sm font-semibold text-primary">{{ sync.status }}</p>
			<p class="m-0 text-sm">{{ sync.description }}</p>
			<Button class="w-fit" @click="sync.set(!sync.enabled)">
				<LockOpenIcon v-if="sync.enabled" aria-hidden="true" />
				<RefreshCwIcon v-else aria-hidden="true" />
				{{ sync.actionLabel }}
			</Button>
		</div>
	</div>
</template>
