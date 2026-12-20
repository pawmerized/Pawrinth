<script setup lang="ts">
import { CheckIcon, DownloadIcon, ExternalIcon, KeyIcon, SpinnerIcon } from '@modrinth/assets'
import {
	Admonition,
	BrowseInstallHeader,
	Button,
	ButtonLink,
	Card,
	commonMessages,
	defineMessages,
	IconButton,
	injectNotificationManager,
	LoadingIndicator,
	NavTabs,
	NewModal,
	ProjectPageHeader,
	ProjectPageVersions,
	ProjectSidebarCompatibility,
	ProjectSidebarCreators,
	ProjectSidebarDetails,
	ProjectSidebarLinks,
	ProjectSidebarTags,
	useVIntl,
} from '@modrinth/ui'
import { configuredXss } from '@modrinth/utils'
import { useQuery } from '@tanstack/vue-query'
import { computed, ref, shallowRef, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import { SwapIcon } from '@/assets/icons/index.js'
import { useInstanceLoader } from '@/features/plus-horizon/instance-loader'
import { injectSettingsActions } from '@/features/settings/settings-actions'
import { getInstanceIconUrl } from '@/helpers/instance'
import {
	type CfCategory,
	type CfDataMode,
	type CfFile,
	type CfInstalledOrigin,
	type CfProject,
	plus_cf_all_files,
	plus_cf_changelog,
	plus_cf_classes,
	plus_cf_data_mode,
	plus_cf_description,
	plus_cf_install_options,
	plus_cf_installed_file,
	plus_cf_project,
} from '@/helpers/plus'
import { get_game_versions, get_loaders } from '@/helpers/tags'
import { instanceDetailQueryOptions } from '@/pages/instance/query-options'
import Gallery from '@/pages/project/Gallery.vue'
import { useBreadcrumb } from '@/shared/breadcrumbs'

import { useCurseforgeInstall } from './install-actions'
import { curseforgeKeyRevision } from './key-state'
import { injectModpackInstall } from './modpack-install-context'
import {
	authorPath,
	classSlugOf,
	errorText,
	toCreators,
	toProjectView,
	toVersionView,
} from './project-adapter'
import { classInfo, LOADER_TYPE_IDS } from './provider-mapping'
import { switchCurseforgeFile } from './website-downloads'

const route = useRoute()
const router = useRouter()
const settingsActions = injectSettingsActions()
const { handleError } = injectNotificationManager()
const { formatMessage } = useVIntl()
const loaderOf = useInstanceLoader()

const messages = defineMessages({
	provider: { id: 'plus.curseforge.provider', defaultMessage: 'CurseForge' },
	openOnCurseforge: { id: 'plus.curseforge.project.website', defaultMessage: 'Open on CurseForge' },
	description: { id: 'plus.curseforge.page.tab.description', defaultMessage: 'Description' },
	versions: { id: 'plus.curseforge.page.tab.versions', defaultMessage: 'Versions' },
	gallery: { id: 'plus.curseforge.page.tab.gallery', defaultMessage: 'Gallery' },
	installed: { id: 'plus.curseforge.installed', defaultMessage: 'Installed' },
	notDistributableHeader: {
		id: 'plus.curseforge.project.not-distributable.header',
		defaultMessage: 'Download on CurseForge',
	},
	notDistributable: {
		id: 'plus.curseforge.project.not-distributable',
		defaultMessage:
			"This project's author doesn't allow downloads through other apps. You can still get it from the CurseForge website.",
	},
	websiteOnly: {
		id: 'plus.curseforge.project.website-only',
		defaultMessage:
			"This project's author only allows downloads from CurseForge's website. Installing opens its download page, and Pawrinth adds the file once your browser has saved it.",
	},
	unsupportedHeader: {
		id: 'plus.curseforge.project.unsupported.header',
		defaultMessage: "Pawrinth can't install this yet",
	},
	unsupported: {
		id: 'plus.curseforge.card.unsupported',
		defaultMessage: "Installing this kind of CurseForge project isn't supported yet.",
	},
	noCompatibleHeader: {
		id: 'plus.project.no-compatible.header',
		defaultMessage: 'No compatible version',
	},
	noCompatibleText: {
		id: 'plus.project.no-compatible.text',
		defaultMessage: 'This project has no version for {target}.',
	},
	alreadyInstalled: {
		id: 'app.project.versions.already-installed',
		defaultMessage: 'Already installed',
	},
	noChangelog: {
		id: 'plus.curseforge.install.no-changelog',
		defaultMessage: "This version doesn't have a changelog.",
	},
	noDescription: {
		id: 'plus.curseforge.page.no-description',
		defaultMessage: "CurseForge doesn't have a description for this project.",
	},
	sampleHeader: { id: 'plus.curseforge.sample', defaultMessage: 'Showing sample data' },
	sampleText: {
		id: 'plus.curseforge.page.sample',
		defaultMessage: "This isn't a real CurseForge project.",
	},
	needsKeyHeader: {
		id: 'plus.curseforge.browse.needs-key',
		defaultMessage: 'CurseForge needs an API key',
	},
	needsKeyText: {
		id: 'plus.curseforge.page.needs-key',
		defaultMessage:
			'CurseForge only shows project details to apps with an API key. Add your own key in Settings, or turn on curse.tools there.',
	},
	keyRejectedHeader: {
		id: 'plus.curseforge.browse.key-rejected',
		defaultMessage: 'CurseForge rejected the API key',
	},
	keyRejectedText: {
		id: 'plus.curseforge.browse.key-rejected.text',
		defaultMessage:
			'No projects can be shown until this is fixed. The key may have been revoked. Add a key of your own or turn on curse.tools in API configuration.',
	},
	openApiSettings: {
		id: 'plus.curseforge.browse.open-api-settings',
		defaultMessage: 'Open API configuration',
	},
	failedHeader: { id: 'plus.curseforge.page.failed', defaultMessage: "Couldn't load this project" },
	retry: { id: 'plus.curseforge.browse.retry', defaultMessage: 'Try again' },
	backToBrowse: { id: 'plus.curseforge.page.back-to-browse', defaultMessage: 'Back to discover' },
	likes: {
		id: 'plus.curseforge.page.likes',
		defaultMessage: '{count, plural, one {like} other {likes}}',
	},
})

const projectId = computed(() => Number(route.params.id))
const tab = computed(() => String(route.params.tab ?? ''))
const instanceId = computed(() => (typeof route.query.i === 'string' ? route.query.i : ''))
const querySuffix = computed(() => {
	const params = new URLSearchParams()
	if (instanceId.value) params.set('i', instanceId.value)
	if (typeof route.query.b === 'string') params.set('b', route.query.b)
	const text = params.toString()
	return text ? `?${text}` : ''
})

const { data: instance } = useQuery(
	computed(() => ({
		...instanceDetailQueryOptions(instanceId.value),
		enabled: !!instanceId.value,
	})),
)

const mode = ref<CfDataMode | null>(null)
const project = shallowRef<CfProject | null>(null)
const classes = shallowRef<CfCategory[]>([])
const description = ref('')
const files = shallowRef<CfFile[]>([])
const loaders = shallowRef<unknown[]>([])
const gameVersions = shallowRef<unknown[]>([])
const plannedFile = shallowRef<CfFile | null>(null)
const plannedChecked = ref(false)
const installedHere = ref(false)
const installedFile = ref<CfInstalledOrigin | null>(null)
const error = ref<string | null>(null)
const loading = ref(true)
const modpackInstall = injectModpackInstall()
const installing = ref(false)
const changelogModal = ref<InstanceType<typeof NewModal> | null>(null)
const changelogTitle = ref('')
const changelogHtml = ref('')

const blocked = computed(() => mode.value === 'needs_key' || mode.value === 'key_rejected')
const classSlug = computed(() => (project.value ? classSlugOf(project.value, classes.value) : ''))
const view = computed(() => (project.value ? toProjectView(project.value, classSlug.value) : null))
const creators = computed(() => (project.value ? toCreators(project.value) : []))
const versionViews = computed(() => files.value.map(toVersionView))
const safeDescription = computed(() => configuredXss.process(description.value))
const isModpack = computed(() => classSlug.value === 'modpacks')
const websiteOnly = computed(() => project.value?.allowModDistribution !== true)
const canInstall = computed(
	() =>
		!(websiteOnly.value && isModpack.value) &&
		classInfo(classSlug.value).installable &&
		mode.value !== 'sample',
)
const busy = computed(
	() => installing.value || modpackInstall.value?.preparing === project.value?.id,
)
const { install: installContent } = useCurseforgeInstall(classes)
const browsePath = computed(() => `/curseforge/${classSlug.value || 'mc-mods'}`)
const backUrl = computed(() => {
	const back = route.query.b
	return typeof back === 'string' && back.startsWith('/curseforge/')
		? back
		: `${browsePath.value}${querySuffix.value}`
})
/** Like Modrinth's, the Versions tab opens filtered to the instance's version and loader. */
const versionsQuery = computed(() => {
	const params = new URLSearchParams(querySuffix.value.slice(1))
	if (instance.value) {
		const loader = instance.value.loader
		if (classInfo(classSlug.value).projectType === 'mod' && loader !== 'vanilla') {
			params.append('l', loader)
		}
		params.append('g', instance.value.game_version)
	}
	const text = params.toString()
	return text ? `?${text}` : ''
})

/** Clicking a version opens its changelog, the way Modrinth's rows open the version's page. */
function changelogLink(version: { id: string }): string {
	const params = new URLSearchParams()
	for (const [key, value] of Object.entries(route.query)) {
		for (const item of Array.isArray(value) ? value : [value]) {
			if (typeof item === 'string' && key !== 'changelog') params.append(key, item)
		}
	}
	params.set('changelog', version.id)
	return `${route.path}?${params.toString()}`
}

const tabLinks = computed(() => {
	const base = `/curseforge/project/${projectId.value}`
	return [
		{ label: formatMessage(messages.description), href: `${base}${querySuffix.value}` },
		{ label: formatMessage(messages.versions), href: `${base}/versions${versionsQuery.value}` },
		{
			label: formatMessage(messages.gallery),
			href: `${base}/gallery${querySuffix.value}`,
			shown: (view.value?.gallery.length ?? 0) > 0,
		},
	]
})
const installContext = computed(() =>
	instance.value
		? {
				name: instance.value.name,
				loader: loaderOf(instance.value),
				gameVersion: instance.value.game_version,
				iconSrc: getInstanceIconUrl(instance.value.icon_path),
				backUrl: backUrl.value,
				backLabel: formatMessage(messages.backToBrowse),
				heading: formatMessage(commonMessages.installingContentLabel),
			}
		: null,
)
const plannedTarget = computed(() => {
	if (!instance.value) return ''
	const needsLoader = classInfo(classSlug.value).projectType === 'mod'
	const loader = instance.value.loader
	return [
		needsLoader && loader !== 'vanilla' ? loader.charAt(0).toUpperCase() + loader.slice(1) : '',
		`Minecraft ${instance.value.game_version}`,
	]
		.filter(Boolean)
		.join(' ')
})

useBreadcrumb({
	slot: 'project',
	id: () => `curseforge-project:${projectId.value}`,
	label: () => project.value?.name ?? formatMessage(commonMessages.loadingLabel),
	to: () => route.fullPath,
	visual: () => ({
		type: 'image',
		src: view.value?.icon_url,
		alt: project.value?.name,
		tintBy: String(projectId.value),
	}),
})

async function loadPlannedVersion(): Promise<void> {
	plannedFile.value = null
	plannedChecked.value = false
	installedFile.value = null
	if (!instanceId.value || !project.value || !canInstall.value || isModpack.value) return
	try {
		installedFile.value = await plus_cf_installed_file(instanceId.value, project.value.id)
		installedHere.value = installedFile.value !== null
		const options = await plus_cf_install_options(instanceId.value, project.value.id, false, null)
		plannedFile.value =
			options.files.find((option) => option.file.id === options.recommended_file_id)?.file ?? null
		plannedChecked.value = true
	} catch {
		plannedChecked.value = false
	}
}

async function load(): Promise<void> {
	loading.value = true
	error.value = null
	project.value = null
	installedHere.value = false
	try {
		mode.value = await plus_cf_data_mode()
		if (blocked.value) return
		const [loadedProject, loadedDescription, loadedClasses, loadedLoaders, loadedGameVersions] =
			await Promise.all([
				plus_cf_project(projectId.value),
				plus_cf_description(projectId.value).catch(() => ''),
				plus_cf_classes(),
				get_loaders().catch(() => []),
				get_game_versions().catch(() => []),
			])
		project.value = loadedProject
		description.value = loadedDescription
		classes.value = loadedClasses
		loaders.value = loadedLoaders
		gameVersions.value = loadedGameVersions
		files.value = await plus_cf_all_files(projectId.value, null, null).catch(() => [])
		void loadPlannedVersion()
		void loadInstanceFiles()
	} catch (cause) {
		error.value = errorText(cause)
	} finally {
		loading.value = false
	}
}

watch(projectId, () => void load(), { immediate: true })
watch(
	[() => route.query.changelog, files],
	([fileId]) => {
		const file = files.value.find((item) => String(item.id) === fileId)
		if (file) void openChangelog(file)
	},
	{ immediate: true },
)

function closeChangelog(): void {
	if (route.query.changelog === undefined) return
	const query = { ...route.query }
	delete query.changelog
	void router.replace({ query })
}
watch(instanceId, () => void loadPlannedVersion())
watch(instance, () => void loadInstanceFiles())

/**
 * A big project's newest files can all be for other Minecraft versions, so the
 * instance's own matching files are fetched too, and the list has all of them.
 */
async function loadInstanceFiles(): Promise<void> {
	const current = project.value
	const target = instance.value
	if (!current || !target) return
	const loaderType =
		classInfo(classSlug.value).projectType === 'mod' ? LOADER_TYPE_IDS[target.loader] : undefined
	const matching = await plus_cf_all_files(
		current.id,
		target.game_version,
		loaderType ?? null,
	).catch(() => [])
	if (project.value?.id !== current.id || matching.length === 0) return
	const known = new Set(files.value.map((file) => file.id))
	files.value = [...files.value, ...matching.filter((file) => !known.has(file.id))].sort(
		(a, b) => Date.parse(b.fileDate) - Date.parse(a.fileDate),
	)
}
watch(curseforgeKeyRevision, () => void load())

function goToCategory(name: string): void {
	const category = project.value?.categories.find((item) => item.name === name)
	if (!category) return
	void router.push(
		`${browsePath.value}?cat=${category.id}${instanceId.value ? `&i=${encodeURIComponent(instanceId.value)}` : ''}`,
	)
}

function goToLoader(loader: string): void {
	void router.push(
		`${browsePath.value}?loader=${encodeURIComponent(loader)}${instanceId.value ? `&i=${encodeURIComponent(instanceId.value)}` : ''}`,
	)
}

function creatorLink(username: string): string {
	const author = project.value?.authors.find((item) => item.name === username)
	return (author && authorPath(author, instanceId.value)) ?? ''
}

async function install(fileId: number | null = null): Promise<void> {
	const current = project.value
	if (!current || busy.value) return
	if (isModpack.value) {
		await modpackInstall.value?.install(current, fileId)
		return
	}
	installing.value = true
	try {
		if (await installContent(current, { instanceId: instanceId.value || null, fileId })) {
			installedHere.value = true
			if (instanceId.value) {
				installedFile.value = await plus_cf_installed_file(instanceId.value, current.id).catch(
					() => null,
				)
			}
		}
	} finally {
		installing.value = false
	}
}

/** Installs the file, or switches to it when another file of the project is installed. */
async function chooseVersion(fileId: number): Promise<void> {
	const current = project.value
	const installed = installedFile.value
	if (!installed || !instanceId.value || !current) {
		await install(fileId)
		return
	}
	if (installed.file_id === fileId || busy.value) return
	installing.value = true
	try {
		await switchCurseforgeFile(instanceId.value, installed.relative_path, current.id, fileId)
		installedFile.value = await plus_cf_installed_file(instanceId.value, current.id)
	} catch (cause) {
		handleError(cause as Error)
	} finally {
		installing.value = false
	}
}

function versionActionLabel(fileId: string): string {
	if (!installedFile.value) return formatMessage(commonMessages.installButton)
	return String(installedFile.value.file_id) === fileId
		? formatMessage(messages.alreadyInstalled)
		: formatMessage(commonMessages.switchToVersionButton)
}

function fileWebsite(fileId: string): string | null {
	const website = project.value?.links.websiteUrl
	return website ? `${website.replace(/\/+$/, '')}/files/${fileId}` : null
}

async function openChangelog(file: CfFile): Promise<void> {
	changelogTitle.value = file.displayName
	changelogHtml.value = configuredXss.process(
		await plus_cf_changelog(file.modId, file.id).catch(() => ''),
	)
	changelogModal.value?.show()
}
</script>

<template>
	<div class="flex flex-col gap-4 p-6">
		<div
			v-if="installContext"
			class="sticky top-0 z-20 -mx-6 -mt-6 rounded-tl-[--radius-xl] border-0 border-b border-solid bg-surface-1 px-3 py-4 border-surface-5"
		>
			<BrowseInstallHeader :install-context="installContext" />
		</div>

		<Admonition
			v-if="blocked"
			:type="mode === 'key_rejected' ? 'critical' : 'info'"
			:header="
				formatMessage(
					mode === 'key_rejected' ? messages.keyRejectedHeader : messages.needsKeyHeader,
				)
			"
		>
			{{
				formatMessage(mode === 'key_rejected' ? messages.keyRejectedText : messages.needsKeyText)
			}}
			<template #actions>
				<Button @click="settingsActions.openApiConfiguration()">
					<KeyIcon aria-hidden="true" />
					{{ formatMessage(messages.openApiSettings) }}
				</Button>
			</template>
		</Admonition>

		<Admonition
			v-else-if="error"
			type="critical"
			:header="formatMessage(messages.failedHeader)"
			inline-actions
		>
			{{ error }}
			<template #actions>
				<Button @click="load">{{ formatMessage(messages.retry) }}</Button>
			</template>
		</Admonition>

		<LoadingIndicator v-else-if="loading" />

		<template v-else-if="project && view">
			<Teleport to="#sidebar-teleport-target">
				<ProjectSidebarCompatibility
					:project="view"
					:tags="{ loaders, gameVersions }"
					:loader-action="goToLoader"
					class="project-sidebar-section"
				/>
				<ProjectSidebarLinks link-target="_blank" :project="view" class="project-sidebar-section" />
				<ProjectSidebarTags
					:project="view"
					:tag-action="goToCategory"
					class="project-sidebar-section"
				/>
				<ProjectSidebarCreators
					:members="creators"
					:org-link="() => ''"
					:user-link="creatorLink"
					:user-link-target="null"
					class="project-sidebar-section"
				/>
				<ProjectSidebarDetails
					:project="view"
					:has-versions="files.length > 0"
					link-target="_blank"
					hide-license
					hide-disclosures
					class="project-sidebar-section"
				/>
			</Teleport>

			<Admonition
				v-if="mode === 'sample'"
				type="info"
				:header="formatMessage(messages.sampleHeader)"
			>
				{{ formatMessage(messages.sampleText) }}
			</Admonition>

			<ProjectPageHeader
				:project="view"
				:followers-label="formatMessage(messages.likes, { count: view.followers })"
				@category="goToCategory"
			>
				<template #actions>
					<span
						class="rounded-full border border-solid border-surface-5 px-3 py-1 text-sm font-semibold text-secondary"
					>
						{{ formatMessage(messages.provider) }}
					</span>
					<ButtonLink
						v-if="project.links.websiteUrl && mode !== 'sample'"
						v-tooltip="formatMessage(messages.openOnCurseforge)"
						size="xl"
						:href="project.links.websiteUrl"
						target="_blank"
					>
						<ExternalIcon aria-hidden="true" />
					</ButtonLink>
					<Button v-if="installedHere" size="xl" disabled>
						<CheckIcon aria-hidden="true" />
						{{ formatMessage(messages.installed) }}
					</Button>
					<Button
						v-else-if="canInstall"
						type="colored"
						color="brand"
						size="xl"
						:disabled="busy"
						@click="install()"
					>
						<SpinnerIcon v-if="busy" class="animate-spin" aria-hidden="true" />
						<DownloadIcon v-else aria-hidden="true" />
						{{
							formatMessage(busy ? commonMessages.installingLabel : commonMessages.installButton)
						}}
					</Button>
				</template>
			</ProjectPageHeader>

			<Admonition
				v-if="mode !== 'sample' && websiteOnly"
				type="info"
				:header="formatMessage(messages.notDistributableHeader)"
			>
				{{ formatMessage(canInstall ? messages.websiteOnly : messages.notDistributable) }}
			</Admonition>
			<Admonition
				v-else-if="mode !== 'sample' && !classInfo(classSlug).installable"
				type="info"
				:header="formatMessage(messages.unsupportedHeader)"
			>
				{{ formatMessage(messages.unsupported) }}
			</Admonition>

			<Admonition
				v-if="instanceId && plannedChecked && !plannedFile && !installedHere"
				type="warning"
				:header="formatMessage(messages.noCompatibleHeader)"
			>
				{{ formatMessage(messages.noCompatibleText, { target: plannedTarget }) }}
			</Admonition>

			<NavTabs :links="tabLinks" />

			<template v-if="tab === 'versions'">
				<ProjectPageVersions
					:loaders="loaders"
					:game-versions="gameVersions"
					:versions="versionViews"
					:project="{ id: String(project.id), slug: project.slug, project_type: view.project_type }"
					:version-link="changelogLink"
				>
					<template #actions="{ version }">
						<IconButton
							v-if="canInstall"
							v-tooltip="versionActionLabel(version.id)"
							type="quiet"
							:color="
								installedFile && String(installedFile.file_id) === version.id ? undefined : 'green'
							"
							:disabled="busy || (!!installedFile && String(installedFile.file_id) === version.id)"
							:label="versionActionLabel(version.id)"
							@click.stop="chooseVersion(Number(version.id))"
						>
							<DownloadIcon v-if="!installedFile" />
							<SwapIcon v-else-if="String(installedFile.file_id) !== version.id" />
							<CheckIcon v-else />
						</IconButton>
						<ButtonLink
							v-if="fileWebsite(version.id) && mode !== 'sample'"
							v-tooltip="formatMessage(commonMessages.openInBrowserButton)"
							type="quiet"
							:href="fileWebsite(version.id)"
							target="_blank"
							class="!w-9 !px-0 !rounded-full"
						>
							<ExternalIcon />
						</ButtonLink>
					</template>
				</ProjectPageVersions>
			</template>
			<Gallery v-else-if="tab === 'gallery'" :project="view" load-through-app />
			<Card v-else>
				<!-- eslint-disable-next-line vue/no-v-html -- sanitized with configuredXss -->
				<div v-if="safeDescription" class="markdown-body" v-html="safeDescription" />
				<p v-else class="m-0 text-secondary">{{ formatMessage(messages.noDescription) }}</p>
			</Card>

			<NewModal
				ref="changelogModal"
				:header="changelogTitle"
				max-width="640px"
				:on-hide="closeChangelog"
			>
				<!-- eslint-disable-next-line vue/no-v-html -- sanitized with configuredXss -->
				<div v-if="changelogHtml" class="markdown-body" v-html="changelogHtml" />
				<p v-else class="m-0 text-secondary">{{ formatMessage(messages.noChangelog) }}</p>
			</NewModal>
		</template>
	</div>
</template>

<style scoped lang="scss">
:global(.project-sidebar-section) {
	padding: 1rem;
	border-bottom: 1px solid var(--brand-gradient-border);
}
</style>
