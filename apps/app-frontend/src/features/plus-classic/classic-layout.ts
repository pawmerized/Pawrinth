import { computed } from 'vue'

import { usePlusSettings } from '@/features/plus-settings/use-plus-settings'

/** Whether pages keep the layouts from before Modrinth's December 2026 redesign. */
export function useClassicLayout() {
	const { settings } = usePlusSettings()
	return computed(() => settings.value?.interface.classic_layout === true)
}
