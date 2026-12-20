<script setup lang="ts">
import { Button, defineMessages, injectNotificationManager, Input, useVIntl } from '@modrinth/ui'
import { useQuery } from '@tanstack/vue-query'
import { computed, ref, watch } from 'vue'

import { instanceRecommendedJavaQueryOptions } from '@/features/instances/queries'
import JavaSelector from '@/features/java/java-selector/index.vue'
import MemorySlider from '@/features/java/memory-slider.vue'
import { javaVersionsQueryOptions } from '@/features/java/queries'
import { checkArgs, isBlocked, splitArgs } from '@/features/plus-java/java-args'
import JavaArgsHelp from '@/features/plus-java/java-args-help.vue'
import {
	plus_memory_set_manual,
	plus_memory_status,
	plus_memory_use_automatic,
	type PlusMemoryStatus,
} from '@/helpers/plus'
import { appSettingsQueryOptions, parseEnvVars, serializeEnvVars } from '@/helpers/settings.ts'
import { getJre } from '@/platform/app-lib/jre/commands'

import { injectInstanceSettings } from './instance-settings-context'
import SettingsSourceHeader from './settings-source-header.vue'
import { useSettingsSource } from './use-settings-source'

const { handleError } = injectNotificationManager()
const { formatMessage } = useVIntl()

const { instance } = injectInstanceSettings()

const settingsQuery = useQuery(appSettingsQueryOptions())
const javaVersionsQuery = useQuery(javaVersionsQueryOptions())
const recommendedJavaQuery = useQuery(
	computed(() => instanceRecommendedJavaQueryOptions(instance.value)),
)

await Promise.all([
	settingsQuery.suspense(),
	javaVersionsQuery.suspense(),
	recommendedJavaQuery.suspense(),
]).catch(handleError)

const recommendedJavaVersion = computed(() => recommendedJavaQuery.data.value)
const defaultJavaPath = computed(() =>
	recommendedJavaVersion.value
		? (javaVersionsQuery.data.value?.[recommendedJavaVersion.value]?.path ?? '')
		: '',
)
const defaultJavaArgs = computed(() => settingsQuery.data.value?.extra_launch_args.join(' ') ?? '')
const defaultEnvVars = computed(() => serializeEnvVars(settingsQuery.data.value?.custom_env_vars))
const defaultMemory = computed(() => settingsQuery.data.value?.memory.maximum ?? 0)

const {
	source,
	values: javaSettings,
	update,
	debouncedField,
} = useSettingsSource({
	read: (current) => ({
		javaPath: current.java_path ?? null,
		javaArgs: current.extra_launch_args?.join(' ') ?? null,
		envVars: current.custom_env_vars ? serializeEnvVars(current.custom_env_vars) : null,
		memory: current.memory?.maximum ?? null,
	}),
	write: (value) => ({
		java_path: value.javaPath ? value.javaPath.replace('java.exe', 'javaw.exe') : null,
		extra_launch_args: value.javaArgs !== null ? splitArgs(value.javaArgs) : null,
		custom_env_vars: value.envVars !== null ? parseEnvVars(value.envVars) : null,
		memory: value.memory !== null ? { maximum: value.memory } : null,
	}),
	defaults: () => ({
		javaPath: defaultJavaPath.value,
		javaArgs: defaultJavaArgs.value,
		envVars: defaultEnvVars.value,
		memory: defaultMemory.value,
	}),
})

const memoryStatus = ref<PlusMemoryStatus | null>(
	await plus_memory_status(instance.value.id).catch(() => null),
)

function formatMemory(mb: number): string {
	return `${Number((mb / 1024).toFixed(1))} GB`
}

function setMemoryManual(): void {
	if (!memoryStatus.value?.automatic) return
	memoryStatus.value = { ...memoryStatus.value, automatic: false }
	plus_memory_set_manual(instance.value.id).catch(handleError)
}

function setMemory(value: number): void {
	setMemoryManual()
	update({ memory: value })
}

async function useRecommendedMemory(): Promise<void> {
	try {
		const status = await plus_memory_use_automatic(instance.value.id)
		memoryStatus.value = status
		if (status.current_mb !== null) update({ memory: status.current_mb })
	} catch (error) {
		handleError(error as Error)
	}
}

const customJavaMajor = ref<number | null>(null)
watch(
	() => javaSettings.value.javaPath,
	async (path) => {
		customJavaMajor.value = path
			? ((await getJre(path).catch(() => null))?.parsed_version ?? null)
			: null
	},
	{ immediate: true },
)

const argsContext = computed(() => ({
	javaMajor: javaSettings.value.javaPath
		? customJavaMajor.value
		: (recommendedJavaVersion.value ?? null),
	memoryMb: javaSettings.value.memory ?? defaultMemory.value,
	loader: instance.value.loader,
}))

/** Arguments Java would refuse stay here unsaved, so the game keeps the last ones that work. */
const blockedJavaArgs = ref<string | null>(null)
const javaArgs = debouncedField(
	() => blockedJavaArgs.value ?? javaSettings.value.javaArgs ?? defaultJavaArgs.value,
	(value) => {
		const blocked = isBlocked(checkArgs(splitArgs(value), argsContext.value))
		blockedJavaArgs.value = blocked ? value : null
		if (!blocked) update({ javaArgs: value })
	},
)

watch(source, (next) => {
	if (next !== 'app') return
	blockedJavaArgs.value = null
	setMemoryManual()
})
const envVars = debouncedField(
	() => javaSettings.value.envVars ?? defaultEnvVars.value,
	(value) => update({ envVars: value }),
)

const messages = defineMessages({
	settingsHeading: {
		id: 'instance.settings.tabs.java.settings-heading',
		defaultMessage: 'Java and memory settings',
	},
	javaInstallation: {
		id: 'instance.settings.tabs.java.java-installation',
		defaultMessage: 'Java installation',
	},
	recommendedJavaVersion: {
		id: 'instance.settings.tabs.java.recommended-java-version',
		defaultMessage: 'Java {version} is recommended for the Minecraft version of this instance.',
	},
	javaPathPlaceholder: {
		id: 'instance.settings.tabs.java.java-path-placeholder',
		defaultMessage: '/path/to/java',
	},
	javaMemory: {
		id: 'instance.settings.tabs.java.java-memory',
		defaultMessage: 'Memory allocation',
	},
	javaArguments: {
		id: 'instance.settings.tabs.java.java-arguments',
		defaultMessage: 'Java arguments',
	},
	enterJavaArguments: {
		id: 'instance.settings.tabs.java.enter-java-arguments',
		defaultMessage: 'Enter Java arguments...',
	},
	javaEnvironmentVariables: {
		id: 'instance.settings.tabs.java.environment-variables',
		defaultMessage: 'Environment variables',
	},
	enterEnvironmentVariables: {
		id: 'instance.settings.tabs.java.enter-environment-variables',
		defaultMessage: 'Enter environmental variables...',
	},
	hooks: {
		id: 'instance.settings.tabs.java.hooks',
		defaultMessage: 'Hooks',
	},
	memoryAutomatic: { id: 'plus.memory.automatic', defaultMessage: 'Set automatically' },
	memoryManual: { id: 'plus.memory.manual', defaultMessage: 'Set by you' },
	memoryRecommended: {
		id: 'plus.memory.recommended',
		defaultMessage: 'The pack recommends {amount}.',
	},
	memoryApplied: {
		id: 'plus.memory.applied',
		defaultMessage: 'Pawrinth set this instance to match.',
	},
	memoryReduced: {
		id: 'plus.memory.reduced',
		defaultMessage:
			'This PC has {total} of memory, so Pawrinth set {amount} to leave enough for Windows and your other apps.',
	},
	memoryManualText: {
		id: 'plus.memory.manual.text',
		defaultMessage:
			'You set this instance’s memory yourself, so Pawrinth leaves it alone. On this PC the recommendation comes to {amount}.',
	},
	memoryUseRecommended: {
		id: 'plus.memory.use-recommended',
		defaultMessage: 'Use the recommended amount',
	},
})
</script>

<template>
	<div class="flex flex-col gap-6">
		<SettingsSourceHeader
			v-model="source"
			tab="java"
			:title="formatMessage(messages.settingsHeading)"
		/>

		<div
			v-if="memoryStatus?.recommended_mb"
			class="flex flex-col items-start gap-2 rounded-xl bg-surface-2 p-3"
		>
			<div class="flex flex-wrap items-center gap-2">
				<span
					class="rounded-full border border-solid px-2 py-0.5 text-xs font-semibold"
					:class="
						memoryStatus.automatic ? 'border-brand text-brand' : 'border-surface-5 text-secondary'
					"
				>
					{{
						formatMessage(memoryStatus.automatic ? messages.memoryAutomatic : messages.memoryManual)
					}}
				</span>
				<span class="text-sm text-primary">
					{{
						formatMessage(messages.memoryRecommended, {
							amount: formatMemory(memoryStatus.recommended_mb),
						})
					}}
				</span>
			</div>
			<p v-if="memoryStatus.automatic && memoryStatus.reduced" class="m-0 text-sm text-secondary">
				{{
					formatMessage(messages.memoryReduced, {
						total: formatMemory(memoryStatus.total_mb),
						amount: formatMemory(memoryStatus.suggested_mb ?? memoryStatus.recommended_mb),
					})
				}}
			</p>
			<p v-else-if="memoryStatus.automatic" class="m-0 text-sm text-secondary">
				{{ formatMessage(messages.memoryApplied) }}
			</p>
			<template v-else>
				<p class="m-0 text-sm text-secondary">
					{{
						formatMessage(messages.memoryManualText, {
							amount: formatMemory(memoryStatus.suggested_mb ?? memoryStatus.recommended_mb),
						})
					}}
				</p>
				<Button @click="useRecommendedMemory">
					{{ formatMessage(messages.memoryUseRecommended) }}
				</Button>
			</template>
		</div>

		<div
			class="flex flex-col gap-4 transition-opacity"
			:class="{ 'opacity-60': source === 'app' }"
			:inert="source === 'app'"
		>
			<section class="flex flex-col">
				<h2 class="m-0 text-lg font-semibold text-contrast">
					{{ formatMessage(messages.javaMemory) }}
				</h2>
				<div class="pt-3">
					<MemorySlider
						id="max-memory"
						:model-value="javaSettings.memory ?? defaultMemory"
						:aria-label="formatMessage(messages.javaMemory)"
						@update:model-value="setMemory"
					/>
				</div>
			</section>

			<section class="flex flex-col">
				<div class="flex flex-col gap-1">
					<h2 class="m-0 text-lg font-semibold text-contrast">
						{{ formatMessage(messages.javaInstallation) }}
					</h2>
					<p v-if="recommendedJavaVersion" class="m-0 text-secondary">
						{{
							formatMessage(messages.recommendedJavaVersion, { version: recommendedJavaVersion })
						}}
					</p>
				</div>
				<div class="pt-3">
					<JavaSelector
						id="java-installation"
						:model-value="{ path: javaSettings.javaPath ?? defaultJavaPath }"
						:placeholder="formatMessage(messages.javaPathPlaceholder)"
						@update:model-value="(val) => update({ javaPath: val?.path ?? '' })"
					/>
				</div>
			</section>

			<section class="flex flex-col">
				<h2 class="m-0 text-lg font-semibold text-contrast">
					{{ formatMessage(messages.javaArguments) }}
				</h2>
				<div class="pt-3">
					<Input
						id="java-args"
						:model-value="javaArgs.model"
						autocomplete="off"
						:placeholder="formatMessage(messages.enterJavaArguments)"
						wrapper-class="w-full"
						@focus="javaArgs.onFocus"
						@blur="javaArgs.onBlur"
						@update:model-value="(value) => (javaArgs.model = String(value ?? ''))"
					/>
				</div>
				<JavaArgsHelp
					:args="javaArgs.model"
					:context="argsContext"
					:own="source === 'custom'"
					@update="(value) => (javaArgs.model = value)"
				/>
			</section>

			<section class="flex flex-col">
				<h2 class="m-0 text-lg font-semibold text-contrast">
					{{ formatMessage(messages.javaEnvironmentVariables) }}
				</h2>
				<div class="pt-3">
					<Input
						id="env-vars"
						:model-value="envVars.model"
						autocomplete="off"
						:placeholder="formatMessage(messages.enterEnvironmentVariables)"
						wrapper-class="w-full"
						@focus="envVars.onFocus"
						@blur="envVars.onBlur"
						@update:model-value="(value) => (envVars.model = String(value ?? ''))"
					/>
				</div>
			</section>
		</div>
	</div>
</template>
