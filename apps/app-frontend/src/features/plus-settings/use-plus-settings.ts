import { getCurrentWebview } from '@tauri-apps/api/webview'
import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window'
import { readonly, ref, shallowRef, watch } from 'vue'

import { readCustomLogo, setCurrentCustomLogo } from '@/features/plus-logos/custom-logo'
import { currentLogo, resolveLogo, setCurrentLogo } from '@/features/plus-logos/logos'
import { applyCustomWindowIcon, applyWindowIcon } from '@/features/plus-logos/window-icon'
import { setThemeLibrary, startThemeEngine } from '@/features/plus-themes/theme-engine'
import { announceChange, onChangeElsewhere } from '@/features/plus-windows/window-sync'
import {
	plus_settings_get,
	plus_settings_patch,
	type PlusSettings,
	type PlusSettingsPatch,
} from '@/helpers/plus'

const BASE_MIN_WIDTH = 1100
const BASE_MIN_HEIGHT = 700

const settings = shallowRef<PlusSettings | null>(null)
const loadFailed = ref(false)

function applyPrivacyClasses(value: PlusSettings['privacy']): void {
	const html = document.documentElement
	html.classList.toggle('plus-blur-names', value.streamer_mode || value.blur_usernames)
	html.classList.toggle('plus-streamer-mode', value.streamer_mode)
}

async function applyUiScale(scale: number): Promise<void> {
	await getCurrentWebview().setZoom(scale)
	await getCurrentWindow().setMinSize(
		new LogicalSize(BASE_MIN_WIDTH * Math.max(scale, 1), BASE_MIN_HEIGHT * Math.max(scale, 1)),
	)
}

let windowShowsCustom = false

function applyLogo(value: PlusSettings['appearance']): void {
	const custom = value.logo === 'custom' ? readCustomLogo(value.custom_logo) : null
	const logo = resolveLogo(value.logo)
	const windowShowsPaw = logo === 'paw' && currentLogo.value === 'paw' && !windowShowsCustom
	setCurrentLogo(logo)
	setCurrentCustomLogo(custom)
	windowShowsCustom = !!custom
	const icon = custom
		? applyCustomWindowIcon(custom)
		: windowShowsPaw
			? null
			: applyWindowIcon(logo)
	void icon?.catch((error) => {
		console.error('Failed to set the window icon', error)
	})
}

function applyInterfaceClasses(value: PlusSettings['interface']): void {
	const html = document.documentElement
	html.classList.toggle('plus-reduce-motion', value.reduce_motion)
	html.classList.toggle('plus-density-compact', value.density === 'compact')
}

/** Loads the settings and applies them. Failures leave stock behavior in place. */
export async function initPlusSettings(): Promise<void> {
	startThemeEngine()
	onChangeElsewhere('plus-settings', async () => {
		const changed = await plus_settings_get()
		settings.value = changed
		setThemeLibrary(changed.appearance.themes, changed.appearance.active_theme_id)
	})
	try {
		const loaded = await plus_settings_get()
		settings.value = loaded
		loadFailed.value = false
		setThemeLibrary(loaded.appearance.themes, loaded.appearance.active_theme_id)
		applyInterfaceClasses(loaded.interface)
		applyPrivacyClasses(loaded.privacy)
		applyLogo(loaded.appearance)
		if (loaded.interface.ui_scale !== 1) {
			await applyUiScale(loaded.interface.ui_scale)
		}
	} catch (error) {
		loadFailed.value = true
		console.error('Failed to load Pawrinth settings', error)
	}
}

/** Reads the settings again after something else changed them, such as turning Horizon on. */
export async function reloadPlusSettings(): Promise<void> {
	settings.value = await plus_settings_get()
	await announceChange('plus-settings')
}

export async function patchPlusSettings(patch: PlusSettingsPatch): Promise<PlusSettings> {
	const updated = await plus_settings_patch(patch)
	settings.value = updated
	await announceChange('plus-settings')
	return updated
}

watch(settings, (value, previous) => {
	if (!value) return
	applyInterfaceClasses(value.interface)
	applyPrivacyClasses(value.privacy)
	if (
		previous &&
		(previous.appearance.logo !== value.appearance.logo ||
			JSON.stringify(previous.appearance.custom_logo) !==
				JSON.stringify(value.appearance.custom_logo))
	) {
		applyLogo(value.appearance)
	}
	if (previous && previous.interface.ui_scale !== value.interface.ui_scale) {
		void applyUiScale(value.interface.ui_scale).catch((error) => {
			console.error('Failed to apply UI scale', error)
		})
	}
})

export function usePlusSettings() {
	return { settings: readonly(settings), loadFailed: readonly(loadFailed) }
}
