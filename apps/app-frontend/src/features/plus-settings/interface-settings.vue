<script setup lang="ts">
import { UploadIcon } from '@modrinth/assets'
import {
	Button,
	defineMessages,
	injectNotificationManager,
	Slider,
	Toggle,
	useVIntl,
} from '@modrinth/ui'
import { convertFileSrc } from '@tauri-apps/api/core'
import { useDebounceFn } from '@vueuse/core'
import { computed, ref } from 'vue'

import ModrinthSettingsImport from '@/features/plus-import/modrinth-settings-import.vue'
import { readCustomLogo } from '@/features/plus-logos/custom-logo'
import CustomLogoEditor from '@/features/plus-logos/custom-logo-editor.vue'
import { LOGO_IDS, type LogoId, resolveLogo } from '@/features/plus-logos/logos'
import PawrinthLogo from '@/features/plus-logos/pawrinth-logo.vue'
import { openSetupWizard } from '@/features/plus-wizard/wizard-state'
import { injectAppSettingsModal } from '@/features/settings/app-settings-modal/context'
import type { PlusSettingsPatch } from '@/helpers/plus'

import { patchPlusSettings, usePlusSettings } from './use-plus-settings'

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()
const { settings } = usePlusSettings()

const messages = defineMessages({
	title: { id: 'plus.interface.title', defaultMessage: 'Interface' },
	logoTitle: { id: 'plus.interface.logo', defaultMessage: 'Logo' },
	logoDescription: {
		id: 'plus.interface.logo.description',
		defaultMessage:
			'Shown in the title bar, on the loading screen and as the window icon on the taskbar. Shortcuts keep the paw.',
	},
	logoPaw: { id: 'plus.interface.logo.paw', defaultMessage: 'Paw' },
	logoMochi: { id: 'plus.interface.logo.mochi', defaultMessage: 'Mochi' },
	logoNova: { id: 'plus.interface.logo.nova', defaultMessage: 'Nova' },
	logoCustom: { id: 'plus.interface.logo.custom', defaultMessage: 'Your own' },
	scaleTitle: { id: 'plus.interface.scale', defaultMessage: 'Interface scale' },
	scaleDescription: {
		id: 'plus.interface.scale.description',
		defaultMessage:
			'Makes the whole app larger or smaller, on top of your Windows display scaling. The smallest window size grows with it.',
	},
	resetScale: { id: 'plus.interface.scale.reset', defaultMessage: 'Reset to 100%' },
	compactTitle: { id: 'plus.interface.compact', defaultMessage: 'Compact layout' },
	compactDescription: {
		id: 'plus.interface.compact.description',
		defaultMessage: 'Tightens text and spacing throughout the app so more fits on screen.',
	},
	classicTitle: { id: 'plus.interface.classic', defaultMessage: 'Classic pages' },
	classicDescription: {
		id: 'plus.interface.classic.description',
		defaultMessage:
			"Brings back the layouts from before Modrinth's December 2026 redesign: all content in one list, servers and worlds together, and the old filters and toolbars. The Files tab and instance settings keep their new look.",
	},
	motionTitle: { id: 'plus.interface.motion', defaultMessage: 'Reduce motion' },
	motionDescription: {
		id: 'plus.interface.motion.description',
		defaultMessage: 'Turns off interface animations and transitions.',
	},
	lastPageTitle: { id: 'plus.interface.last-page', defaultMessage: 'Reopen the last page' },
	lastPageDescription: {
		id: 'plus.interface.last-page.description',
		defaultMessage: 'Start on the page you had open instead of your default page.',
	},
	setupTitle: { id: 'plus.interface.setup', defaultMessage: 'First-launch setup' },
	setupDescription: {
		id: 'plus.interface.setup.description',
		defaultMessage: 'Run the setup steps again. Your instances and settings are kept.',
	},
	setupAction: { id: 'plus.interface.setup.action', defaultMessage: 'Run setup' },
	resetAll: { id: 'plus.interface.reset-all', defaultMessage: 'Reset interface settings' },
})

const settingsModal = injectAppSettingsModal()

function runSetup(): void {
	settingsModal.close()
	openSetupWizard()
}

const logoNames = {
	paw: messages.logoPaw,
	mochi: messages.logoMochi,
	nova: messages.logoNova,
} as const

const savedCustomLogo = computed(() => readCustomLogo(settings.value?.appearance.custom_logo))
const customChosen = computed(
	() => settings.value?.appearance.logo === 'custom' && !!savedCustomLogo.value,
)
const chosenLogo = computed(() =>
	customChosen.value ? null : resolveLogo(settings.value?.appearance.logo),
)
const customLogoEditor = ref<InstanceType<typeof CustomLogoEditor> | null>(null)

async function chooseCustomLogo(): Promise<void> {
	if (!savedCustomLogo.value) {
		await customLogoEditor.value?.choose()
		return
	}
	try {
		await patchPlusSettings({ appearance: { logo: 'custom' } })
	} catch (error) {
		handleError(error as Error)
	}
}

async function chooseLogo(logo: LogoId): Promise<void> {
	try {
		await patchPlusSettings({ appearance: { logo: logo === 'paw' ? null : logo } })
	} catch (error) {
		handleError(error as Error)
	}
}

const scalePercent = computed(() => Math.round((settings.value?.interface.ui_scale ?? 1) * 100))

async function update(value: NonNullable<PlusSettingsPatch['interface']>): Promise<void> {
	try {
		await patchPlusSettings({ interface: value })
	} catch (error) {
		handleError(error as Error)
	}
}

const updateScale = useDebounceFn((percent: number) => update({ ui_scale: percent / 100 }), 400)

function resetAll(): Promise<void> {
	return update({
		ui_scale: 1,
		density: 'comfortable',
		reduce_motion: false,
		remember_last_page: false,
		classic_layout: false,
	})
}
</script>

<template>
	<section v-if="settings">
		<h2 class="m-0 text-xl font-semibold text-contrast">{{ formatMessage(messages.title) }}</h2>
		<div class="mt-4 flex flex-col gap-6">
			<div>
				<h3 class="m-0 text-lg font-semibold text-contrast">
					{{ formatMessage(messages.logoTitle) }}
				</h3>
				<p class="m-0 mt-1">{{ formatMessage(messages.logoDescription) }}</p>
				<div class="mt-3 flex flex-wrap gap-3">
					<button
						v-for="logo in LOGO_IDS"
						:key="logo"
						type="button"
						class="flex w-28 cursor-pointer flex-col items-center gap-2 rounded-2xl border-2 border-solid bg-surface-3 p-3 text-primary transition-[filter] hover:brightness-110 focus-visible:brightness-110"
						:class="chosenLogo === logo ? 'border-brand text-contrast' : 'border-surface-5'"
						:aria-pressed="chosenLogo === logo"
						:data-logo="logo"
						@click="chooseLogo(logo)"
					>
						<PawrinthLogo :logo="logo" mark-only class="size-16" aria-hidden="true" />
						<span class="font-semibold">{{ formatMessage(logoNames[logo]) }}</span>
					</button>
					<button
						type="button"
						class="flex w-28 cursor-pointer flex-col items-center gap-2 rounded-2xl border-2 border-solid bg-surface-3 p-3 text-primary transition-[filter] hover:brightness-110 focus-visible:brightness-110"
						:class="customChosen ? 'border-brand text-contrast' : 'border-surface-5'"
						:aria-pressed="customChosen"
						data-logo="custom"
						@click="chooseCustomLogo"
					>
						<span class="flex size-16 items-center justify-center">
							<img
								v-if="savedCustomLogo"
								:src="convertFileSrc(savedCustomLogo.path)"
								alt=""
								class="max-h-16 max-w-16 object-contain"
								:class="{ 'rounded-xl': savedCustomLogo.rounded }"
							/>
							<UploadIcon v-else class="size-8" aria-hidden="true" />
						</span>
						<span class="font-semibold">{{ formatMessage(messages.logoCustom) }}</span>
					</button>
				</div>
				<CustomLogoEditor ref="customLogoEditor" class="mt-3" />
			</div>

			<div>
				<div class="flex items-center justify-between gap-4">
					<div>
						<h3 class="m-0 text-lg font-semibold text-contrast">
							{{ formatMessage(messages.scaleTitle) }}
						</h3>
						<p class="m-0 mt-1">{{ formatMessage(messages.scaleDescription) }}</p>
					</div>
					<Button
						:disabled="scalePercent === 100"
						class="shrink-0"
						@click="update({ ui_scale: 1 })"
					>
						{{ formatMessage(messages.resetScale) }}
					</Button>
				</div>
				<Slider
					class="mt-3"
					:model-value="scalePercent"
					:min="80"
					:max="150"
					:step="5"
					:snap-points="[100, 125]"
					unit="%"
					force-step
					@update:model-value="updateScale($event)"
				/>
			</div>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-lg font-semibold text-contrast">
						{{ formatMessage(messages.classicTitle) }}
					</h3>
					<p class="m-0 mt-1">{{ formatMessage(messages.classicDescription) }}</p>
				</div>
				<Toggle
					id="plus-classic-layout"
					:model-value="settings.interface.classic_layout"
					@update:model-value="update({ classic_layout: $event })"
				/>
			</div>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-lg font-semibold text-contrast">
						{{ formatMessage(messages.compactTitle) }}
					</h3>
					<p class="m-0 mt-1">{{ formatMessage(messages.compactDescription) }}</p>
				</div>
				<Toggle
					id="plus-compact-layout"
					:model-value="settings.interface.density === 'compact'"
					@update:model-value="update({ density: $event ? 'compact' : 'comfortable' })"
				/>
			</div>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-lg font-semibold text-contrast">
						{{ formatMessage(messages.motionTitle) }}
					</h3>
					<p class="m-0 mt-1">{{ formatMessage(messages.motionDescription) }}</p>
				</div>
				<Toggle
					id="plus-reduce-motion"
					:model-value="settings.interface.reduce_motion"
					@update:model-value="update({ reduce_motion: $event })"
				/>
			</div>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-lg font-semibold text-contrast">
						{{ formatMessage(messages.lastPageTitle) }}
					</h3>
					<p class="m-0 mt-1">{{ formatMessage(messages.lastPageDescription) }}</p>
				</div>
				<Toggle
					id="plus-remember-last-page"
					:model-value="settings.interface.remember_last_page"
					@update:model-value="update({ remember_last_page: $event })"
				/>
			</div>

			<div class="flex items-center justify-between gap-4">
				<div>
					<h3 class="m-0 text-lg font-semibold text-contrast">
						{{ formatMessage(messages.setupTitle) }}
					</h3>
					<p class="m-0 mt-1">{{ formatMessage(messages.setupDescription) }}</p>
				</div>
				<Button class="shrink-0" @click="runSetup">{{
					formatMessage(messages.setupAction)
				}}</Button>
			</div>

			<div>
				<Button @click="resetAll">{{ formatMessage(messages.resetAll) }}</Button>
			</div>
		</div>
		<ModrinthSettingsImport class="mt-6" />
	</section>
</template>
