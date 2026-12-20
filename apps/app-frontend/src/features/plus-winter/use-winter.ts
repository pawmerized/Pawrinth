import { useWindowFocus } from '@vueuse/core'
import { computed } from 'vue'

import { useTheme } from '@/composables/use-theme'
import { useThemeLibrary } from '@/features/plus-themes/theme-engine'
import { SNOW_DAY_THEME_ID, WINTER_THEME_ID } from '@/features/plus-themes/theme-presets'

/**
 * Whether one of the two winter themes is on: `dark` for the night and `light` for the day.
 * A copy of them from the theme editor only has their colors. Turning off advanced rendering
 * hides the scene too.
 */
export function useWinter() {
	const appTheme = useTheme()
	const { selectedTheme } = useThemeLibrary()
	const focused = useWindowFocus()
	const winter = computed(() => {
		const theme = selectedTheme.value
		const isWinter = theme?.id === WINTER_THEME_ID || theme?.id === SNOW_DAY_THEME_ID
		return isWinter && theme.base === appTheme.active && appTheme.advancedRendering
			? theme.base
			: null
	})
	/** Everything holds still while another window is in front, so it costs nothing next to a game. */
	return { winter, still: computed(() => !focused.value) }
}
