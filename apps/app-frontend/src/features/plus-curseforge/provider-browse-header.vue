<script setup lang="ts">
import { BrowseInstallHeader, type BrowseTarget, commonMessages, useVIntl } from '@modrinth/ui'
import { computed } from 'vue'

import { useAppSettings } from '@/composables/use-app-settings.ts'
import StickyBrowseHeader from '@/features/browse/StickyBrowseHeader.vue'
import InstanceHeaderBadges from '@/features/instances/InstanceHeaderBadges.vue'
import InstanceMetadataItems from '@/features/instances/InstanceMetadataItems.vue'
import { getInstanceIconUrl } from '@/helpers/instance'
import type { GameInstance } from '@/helpers/types'

const props = defineProps<{ instance: GameInstance; backLabel: string; backTo?: string }>()

const { formatMessage } = useVIntl()
const appSettings = useAppSettings()

const target = computed<BrowseTarget>(() => ({
	name: props.instance.name,
	iconSrc: getInstanceIconUrl(props.instance.icon_path),
	tintBy: props.instance.id,
	heading: formatMessage(commonMessages.installingContentLabel),
	back: {
		to: props.backTo ?? `/instance/${encodeURIComponent(props.instance.id)}`,
		label: props.backLabel,
	},
}))
</script>

<template>
	<StickyBrowseHeader class="mb-2">
		<BrowseInstallHeader :target="target">
			<template #badges>
				<InstanceHeaderBadges :instance="instance" />
			</template>
			<template #metadata>
				<InstanceMetadataItems
					:instance="instance"
					:show-instance-play-time="appSettings.showPlayTime"
				/>
			</template>
		</BrowseInstallHeader>
	</StickyBrowseHeader>
</template>
