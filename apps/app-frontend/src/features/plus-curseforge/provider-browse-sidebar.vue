<script setup lang="ts">
import { BrowseSidebar, LegacyBrowseSidebar } from '@modrinth/ui'

import { useAppSettings } from '@/composables/use-app-settings.ts'

defineProps<{ lockedBy?: string }>()

const appSettings = useAppSettings()
</script>

<template>
	<BrowseSidebar
		v-if="appSettings.getFeatureFlag('filter_sidebar_redesign')"
		:locked-by="lockedBy"
	/>
	<LegacyBrowseSidebar v-else layout="app" />
</template>
