<script setup lang="ts">
import { BrowseSidebar, LegacyBrowseSidebar } from '@modrinth/ui'

import { useAppSettings } from '@/composables/use-app-settings.ts'
import { useClassicLayout } from '@/features/plus-classic/classic-layout'

defineProps<{ lockedBy?: string }>()

const appSettings = useAppSettings()
const classic = useClassicLayout()
</script>

<template>
	<BrowseSidebar
		v-if="!classic && appSettings.getFeatureFlag('filter_sidebar_redesign')"
		:locked-by="lockedBy"
	/>
	<LegacyBrowseSidebar v-else layout="app" />
</template>
