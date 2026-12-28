<script setup>
import { ModrinthApiError } from '@modrinth/api-client'
import {
	ArrowLeftRightIcon,
	CompassIcon,
	ImageIcon,
	LogInIcon,
	LogOutIcon,
	PlayIcon,
	PlusIcon,
	RefreshCwIcon,
	SettingsIcon,
	ShirtIcon,
	SpinnerIcon,
	ToggleRightIcon,
	UserIcon,
	UserPlusIcon,
	XIcon,
} from '@modrinth/assets'
import {
	AccountSwitchOverlay,
	Admonition,
	Avatar,
	commonMessages,
	commonSettingsMessages,
	ContentInstallModal,
	ContentUpdaterModal,
	createServerInviteHandoff,
	createServerOnboardingFlow,
	CreationFlowModal,
	defineMessages,
	I18nDebugPanel,
	IconButton,
	LoadingBar,
	NotificationPanel,
	PopupNotificationPanel,
	provideFileDownload,
	provideIconCache,
	provideLoadingState,
	provideModalBehavior,
	provideModrinthClient,
	provideNotificationManager,
	providePageContext,
	providePopupNotificationManager,
	provideServerInviteHandoff,
	provideServerOnboardingFlow,
	ServerOnboardingModal,
	TeleportOverflowMenu,
	TooltipDirective,
	useDebugLogger,
	useFormatBytes,
	UserRoleIcon,
	useVIntl,
} from '@modrinth/ui'
import { useQueries, useQuery, useQueryClient } from '@tanstack/vue-query'
import { getVersion } from '@tauri-apps/api/app'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { fetch as tauriFetch } from '@tauri-apps/plugin-http'
import { openUrl } from '@tauri-apps/plugin-opener'
import { type } from '@tauri-apps/plugin-os'
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { RouterView, useRoute, useRouter } from 'vue-router'

import { getReusableStoredAccount } from '@/app/runtime/reusable-stored-account'
import { useAppZoom } from '@/app/runtime/use-app-zoom'
import { useRouteLoading } from '@/app/runtime/use-route-loading'
import { useSharedInstanceLockSync } from '@/app/runtime/use-shared-instance-lock-sync'
import RouteScope from '@/app/shell/RouteScope.vue'
import AppSidebar from '@/app/shell/sidebar/index.vue'
import AppTitleBar from '@/app/shell/title-bar/index.vue'
import { trackExternalFileDownload } from '@/components/ui/download-manager/external-file-downloads'
import ErrorModal from '@/components/ui/ErrorModal.vue'
import AddServerToInstanceModal from '@/components/ui/install_flow/AddServerToInstanceModal.vue'
import UnknownPackWarningModal from '@/components/ui/install_flow/UnknownPackWarningModal.vue'
import IconEditorModal from '@/components/ui/instance_settings/InstanceIconEditorModal.vue'
import MinecraftAuthErrorModal from '@/components/ui/minecraft-auth-error-modal/MinecraftAuthErrorModal.vue'
import MinecraftRequiredModal from '@/components/ui/minecraft-required-modal/MinecraftRequiredModal.vue'
import InstallToPlayModal from '@/components/ui/modal/InstallToPlayModal.vue'
import ModpackAlreadyInstalledModal from '@/components/ui/modal/ModpackAlreadyInstalledModal.vue'
import ModrinthAccountRequiredModal from '@/components/ui/modal/ModrinthAccountRequiredModal.vue'
import UpdateToPlayModal from '@/components/ui/modal/UpdateToPlayModal.vue'
import NavButton from '@/components/ui/NavButton.vue'
import QuickInstanceSwitcher from '@/components/ui/QuickInstanceSwitcher.vue'
import SharedInstanceInviteHandler from '@/components/ui/shared-instances/shared-instance-invite-handler/index.vue'
import SplashScreen from '@/components/ui/SplashScreen.vue'
import { useCheckDisableMouseover } from '@/composables/macCssFix.js'
import { useAppEvent } from '@/composables/use-app-event'
import { useAppSettings } from '@/composables/use-app-settings.ts'
import { useError } from '@/composables/use-error.js'
import { useInstanceMetadataRefresh } from '@/composables/use-instance-metadata-refresh'
import { useQuickInstanceLimit } from '@/composables/use-quick-instance-limit.ts'
import { isDarkTheme, useTheme } from '@/composables/use-theme.ts'
import { config } from '@/config'
import { useBrowseRoutePrefetch } from '@/features/browse/use-browse-route-prefetch'
import InstanceActionModals from '@/features/instances/instance-actions/instance-action-modals.vue'
import {
	createInstanceLaunchState,
	provideInstanceLaunchState,
} from '@/features/instances/launch-state'
import {
	instanceKeys,
	instanceListQueryOptions,
	screenshotKeys,
} from '@/features/instances/queries'
import SharedInstanceLockNotice from '@/features/instances/SharedInstanceLockNotice.vue'
import { maxMemoryQueryOptions } from '@/features/java/queries'
import SharedInstanceModals from '@/features/library/shared-instances/SharedInstanceModals.vue'
import { provideMinecraftAccounts } from '@/features/minecraft-accounts/context'
import CurseforgeModpackInstall from '@/features/plus-curseforge/modpack-install.vue'
import { provideModpackInstall } from '@/features/plus-curseforge/modpack-install-context'
import WebsiteDownloadModal from '@/features/plus-curseforge/website-download-modal.vue'
import { closeWebsiteDownloads } from '@/features/plus-curseforge/website-downloads'
import { CREATION_FIXED_VERSION_LOADERS, CREATION_LOADERS } from '@/features/plus-horizon/horizon'
import {
	hasOpenHolds,
	useModLibraryAutoInstall,
	whenHoldsReleased,
} from '@/features/plus-mod-library/auto-install'
import RequiredModsModal from '@/features/plus-mods/required-mods-modal.vue'
import { rememberPrivateNames, usePrivacy } from '@/features/plus-privacy/use-privacy'
import QuickSearchModal from '@/features/plus-quick-search/quick-search-modal.vue'
import ServerConsoleModal from '@/features/plus-server-pack/server-console-modal.vue'
import { restoreLastPage } from '@/features/plus-settings/last-page'
import { initPlusSettings, reloadPlusSettings } from '@/features/plus-settings/use-plus-settings'
import PlusBackgroundLayer from '@/features/plus-themes/background-layer.vue'
import {
	forgetMiddleClick,
	handleMiddleClick,
	isPageWindow,
	keepSparePageWindow,
	openMiddleClickedPagesInWindows,
	startedAsSpare,
	waitAsSpare,
} from '@/features/plus-windows/page-windows'
import { onChangeElsewhere } from '@/features/plus-windows/window-sync'
import WinterDrift from '@/features/plus-winter/winter-drift.vue'
import WinterScene from '@/features/plus-winter/winter-scene.vue'
import SetupWizard from '@/features/plus-wizard/setup-wizard.vue'
import AppSettingsModal from '@/features/settings/app-settings-modal/index.vue'
import { provideSettingsActions } from '@/features/settings/settings-actions'
import NewUpdateModal from '@/features/updates/new-update-modal/index.vue'
import { getAccountAppearance, rememberAccountAppearance } from '@/helpers/account-appearance.ts'
import { check_reachable } from '@/helpers/auth.js'
import { get_user, get_user_many, get_version } from '@/helpers/cache.js'
import { gameSettingsQueryOptions } from '@/helpers/game-options'
import {
	can_current_user_use_shared_instances,
	get as getInstance,
	run,
	set_global_synced_option,
} from '@/helpers/instance'
import {
	get as getCreds,
	getAll as getAllCreds,
	login,
	logout,
	removeUser,
	reportSessionValidation,
	setActive,
} from '@/helpers/mr_auth.ts'
import { mergeUrlQuery, parseModrinthLink } from '@/helpers/project-links.ts'
import {
	appSettingsKeys,
	appSettingsQueryOptions,
	get as getSettings,
	set as setSettings,
} from '@/helpers/settings.ts'
import { debugStartup, traceStartupStep } from '@/helpers/startup-debug'
import { get_opening_command, initialize_state } from '@/helpers/state'
import {
	gameOptionsSyncSourcesQueryOptions,
	globalSyncedOptionsQueryOptions,
	initializedSyncedOptionsQueryOptions,
	syncedOptionsKeys,
	syncedServersQueryOptions,
} from '@/helpers/synced-options'
import { syncedPackQueryOptions } from '@/helpers/synced-packs'
import { get_user_preferences } from '@/helpers/user-preferences.ts'
import { parse_modrinth_user_link } from '@/helpers/users'
import {
	areUpdatesEnabled,
	enqueueUpdateForInstallation,
	getOS,
	getUpdateSize,
	isDev,
	isNetworkMetered,
	setRestartAfterPendingUpdate,
} from '@/helpers/utils.js'
import i18n, { setLocale } from '@/i18n.config'
import { createFileDownload } from '@/platform/adapters/file-download'
import { createIconCache } from '@/platform/adapters/icon-cache'
import { startJoinServer, startJoinSingleplayerWorld } from '@/platform/app-lib/worlds/commands'
import { createAppClient } from '@/platform/modrinth-client'
import {
	appUpdateState,
	downloadAvailableAppUpdate,
	getNextAppUpdatePopupTime,
	installAvailableAppUpdate,
	markAppUpdateActionable,
	markAppUpdatePopupShown,
	openAppUpdateChangelog,
	setAppUpdateActions,
} from '@/providers/app-update.ts'
import { createContentInstall, provideContentInstall } from '@/providers/content-install'
import {
	provideAppUpdateDownloadProgress,
	subscribeToDownloadProgress,
} from '@/providers/download-progress.ts'
import { createServerInstall, provideServerInstall } from '@/providers/server-install'
import { setupProviders } from '@/providers/setup'
import { setupAppEventsProvider } from '@/providers/setup/app-events'
import { setupAuthProvider } from '@/providers/setup/auth'
import { setupAppUserPreferencesProvider } from '@/providers/setup/user-preferences.ts'
import { createBreadcrumbManager, provideBreadcrumbManager } from '@/shared/breadcrumbs'
import { appMessages } from '@/utils/app-messages'

import { AppNotificationManager } from './providers/app-notifications'
import { AppPopupNotificationManager } from './providers/app-popup-notifications'

debugStartup('App setup entered')
const appSettings = useAppSettings()
const appTheme = useTheme()
const quickInstances = useQuickInstanceLimit()
const router = useRouter()
const route = useRoute()
const { channel: appEventChannel, events: appEvents } = setupAppEventsProvider()
useInstanceMetadataRefresh(appEvents)
const breadcrumbManager = createBreadcrumbManager()
provideBreadcrumbManager(breadcrumbManager)

const PAWRINTH_RELEASES_URL = 'https://github.com/pawmerized/Pawrinth/releases'
const PAWRINTH_UPDATES_URL = `${PAWRINTH_RELEASES_URL}/latest/download/latest.json`
const APP_LEFT_NAV_WIDTH = '4rem'
const SIDEBAR_WIDTH = '300px'
const credentials = ref()
const storedModrinthAccounts = ref([])
let credentialsRefreshId = 0
let startupCredentialsChecked = false
const sidebarToggled = ref(true)
watch(
	() => appSettings.toggleSidebar,
	(toggleSidebar) => {
		sidebarToggled.value = !toggleSidebar
	},
)
const forceSidebar = computed(
	() =>
		route.path.startsWith('/browse') ||
		route.path.startsWith('/curseforge') ||
		route.path.startsWith('/technic') ||
		route.path.startsWith('/project') ||
		route.path.startsWith('/user'),
)
const sidebarVisible = computed(() => sidebarToggled.value || forceSidebar.value)

/** CurseForge and Technic browsing count as Discover, like Modrinth's. */
function isDiscoverPage(current) {
	return (
		current.path.startsWith('/browse') ||
		current.path === '/technic' ||
		(current.path.startsWith('/curseforge') && !current.path.startsWith('/curseforge/project'))
	)
}

function isDiscoverSubpage(current) {
	return ['/project', '/curseforge/project', '/technic/pack'].some((prefix) =>
		current.path.startsWith(prefix),
	)
}

const notificationManager = new AppNotificationManager()
provideNotificationManager(notificationManager)
const { handleError, addNotification } = notificationManager
useAppZoom(handleError)
if (!isPageWindow) {
	useModLibraryAutoInstall(appEvents, (notification) => addNotification(notification))
} else {
	// Creating an instance with a mod runs here, so closing mid-way only hides the pop-out,
	// and it comes back if that install ends with a warning or an error.
	void getCurrentWindow().onCloseRequested(async (event) => {
		if (!hasOpenHolds()) return
		event.preventDefault()
		// Nobody can download from CurseForge's website for a hidden window.
		closeWebsiteDownloads()
		const shown = new Set(notificationManager.getNotifications().map((n) => n.id))
		await getCurrentWindow().hide()
		await whenHoldsReleased()
		const problem = notificationManager
			.getNotifications()
			.some((n) => !shown.has(n.id) && (n.type === 'error' || n.type === 'warning'))
		await (problem ? invoke('show_window') : getCurrentWindow().destroy())
	})
}
openMiddleClickedPagesInWindows(router, handleError)
if (!isPageWindow) keepSparePageWindow(handleError)
// A duplicate of a Horizon instance gets its Horizon setting from the backend.
useAppEvent(
	'install_job',
	(job) => {
		if (job.kind === 'duplicate_instance' && job.status === 'succeeded') {
			reloadPlusSettings().catch(() => {})
		}
	},
	appEvents,
)

useAppEvent(
	'warning',
	(event) =>
		addNotification({
			title: formatMessage(messages.warning),
			text: event.message,
			type: 'warning',
		}),
	appEvents,
)

const popupNotificationManager = new AppPopupNotificationManager()
providePopupNotificationManager(popupNotificationManager)
const { addPopupNotification } = popupNotificationManager

const tauriApiClient = createAppClient()
provideModrinthClient(tauriApiClient)
useBrowseRoutePrefetch(tauriApiClient)
provideServerOnboardingFlow(createServerOnboardingFlow())
provideServerInviteHandoff(createServerInviteHandoff())
provideFileDownload(createFileDownload(tauriApiClient, trackExternalFileDownload))
provideIconCache(createIconCache())
provideInstanceLaunchState(createInstanceLaunchState())
useQuery({
	queryKey: computed(() => instanceKeys.sharedEligibility(credentials.value?.user?.id)),
	queryFn: can_current_user_use_shared_instances,
	enabled: () => !!credentials.value?.session && !!credentials.value?.user?.id,
	retry: false,
	staleTime: Infinity,
	refetchOnMount: false,
	refetchOnWindowFocus: false,
	refetchOnReconnect: false,
})
const offline = ref(!navigator.onLine)
window.addEventListener('offline', () => {
	offline.value = true
})
window.addEventListener('online', () => {
	offline.value = false
})
providePageContext({
	hierarchicalSidebarAvailable: ref(true),
	showAds: ref(false),
	adConsentAvailable: ref(false),
	floatingActionBarOffsets: {
		left: ref(APP_LEFT_NAV_WIDTH),
		right: computed(() => (sidebarVisible.value ? SIDEBAR_WIDTH : '0px')),
	},
	featureFlags: {
		serverRamAsBytesAlwaysOn: computed(() =>
			appSettings.getFeatureFlag('server_ram_as_bytes_always_on'),
		),
	},
	openExternalUrl: (url) => void openUrl(url),
})
provideModalBehavior({
	noblur: computed(() => !appTheme.advancedRendering),
})

const creationIconEditorModal = ref(null)
const creationGeneratedIcon = ref(null)
const creationIconTarget = ref('creation-flow')

const {
	installationModal,
	unknownPackWarningModal,
	fetchExistingInstanceNames,
	handleCreate,
	installPackFile,
	handleBrowseModpacks,
	searchProjects,
	getLoaderManifest,
	setModpackAlreadyInstalledModal,
	handleModpackDuplicateCreateAnyway,
	handleModpackDuplicateGoToInstance,
	onboardingChecklist,
	tags,
} = setupProviders(
	tauriApiClient,
	notificationManager,
	popupNotificationManager,
	appEvents,
	(iconPath) =>
		creationGeneratedIcon.value?.path === iconPath ? creationGeneratedIcon.value.config : null,
	() => curseforgeModpackInstall.value,
)

async function randomizeCreationIcon() {
	const generated = await creationIconEditorModal.value?.randomizeAndSave()
	if (!generated) return null

	creationGeneratedIcon.value = { path: generated.iconPath, config: generated.config }
	return {
		path: generated.iconPath,
		previewUrl: convertFileSrc(generated.iconPath),
	}
}

function customizeCreationIcon() {
	creationIconTarget.value = 'creation-flow'
	creationIconEditorModal.value?.show()
}

function customizeContentInstallIcon() {
	creationIconTarget.value = 'content-install'
	creationIconEditorModal.value?.show()
}

function onCreationIconSaved(iconPath, config) {
	creationGeneratedIcon.value = { path: iconPath, config }
	if (creationIconTarget.value === 'content-install') {
		modInstallModal.value?.setIcon(iconPath, convertFileSrc(iconPath))
		return
	}

	const context = installationModal.value?.ctx
	if (!context) return

	context.instanceIcon.value = null
	context.instanceIconUrl.value = convertFileSrc(iconPath)
	context.instanceIconPath.value = iconPath
}

let liveNotificationsEnabled = true

const os = ref('')
const isDevEnvironment = ref(false)

const stateInitialized = ref(false)
const globalSyncedOptionsQuery = useQuery({
	...globalSyncedOptionsQueryOptions(),
	enabled: computed(() => stateInitialized.value && !isPageWindow),
})
// Pop-out windows only show a project page, so they skip the game options the library uses.
useQueries({
	queries: computed(() =>
		[
			appSettingsQueryOptions(),
			instanceListQueryOptions(),
			maxMemoryQueryOptions(),
			...(isPageWindow
				? []
				: [
						gameSettingsQueryOptions(),
						initializedSyncedOptionsQueryOptions(),
						gameOptionsSyncSourcesQueryOptions(),
						syncedServersQueryOptions(),
						syncedPackQueryOptions('resourcepack'),
						syncedPackQueryOptions('datapack'),
					]),
		].map((options) => ({
			...options,
			enabled: stateInitialized.value && options.enabled !== false,
		})),
	),
})

const isMaximized = ref(false)
const isFullscreen = ref(false)

watch([os, isFullscreen], ([osName, fullscreen]) => {
	document.documentElement.classList.toggle('mac-traffic-lights', osName === 'MacOS' && !fullscreen)
})

const authUnreachableDebug = useDebugLogger('AuthReachableChecker')
const authServerQuery = useQuery({
	queryKey: ['authServerReachability'],
	queryFn: async () => {
		await check_reachable()
		authUnreachableDebug('Auth servers are reachable')
		return true
	},
	refetchInterval: 5 * 60 * 1000, // 5 minutes
	retry: false,
	refetchOnWindowFocus: false,
	enabled: !isPageWindow,
})

const authUnreachable = computed(() => {
	if (authServerQuery.isError.value && !authServerQuery.isLoading.value) {
		console.warn('Failed to reach auth servers', authServerQuery.error.value)
		return true
	}
	return false
})

let unlistenEditMenu

function handleEditMenuAction(action) {
	const event = new CustomEvent(`edit-menu:${action}`, { cancelable: true })
	if (document.dispatchEvent(event)) document.execCommand(action)
}

onMounted(async () => {
	try {
		const listeners = await Promise.all([
			listen('edit-menu://undo', () => handleEditMenuAction('undo')),
			listen('edit-menu://redo', () => handleEditMenuAction('redo')),
		])
		unlistenEditMenu = () => listeners.forEach((unlisten) => unlisten())
	} catch (error) {
		handleError(error)
	}

	await useCheckDisableMouseover()

	document.querySelector('body').addEventListener('click', handleClick)
	document.querySelector('body').addEventListener('auxclick', handleMiddleClick)
	document.addEventListener('pointerdown', forgetMiddleClick, true)
	document.querySelector('body').addEventListener('contextmenu', handleContextMenu)

	if (!isPageWindow) checkUpdates()
})

onUnmounted(async () => {
	document.querySelector('body').removeEventListener('click', handleClick)
	document.querySelector('body').removeEventListener('auxclick', handleMiddleClick)
	document.removeEventListener('pointerdown', forgetMiddleClick, true)
	document.querySelector('body').removeEventListener('contextmenu', handleContextMenu)
	unlistenEditMenu?.()
	clearDelayedUpdatePopup()

	await unlistenUpdateDownload?.()
})

const { formatMessage } = useVIntl()
const formatBytes = useFormatBytes()

const messages = defineMessages({
	warning: { id: 'app.notification.warning', defaultMessage: 'Warning' },
	updateDownloadMissingVersion: {
		id: 'app.update.download-error.missing-version',
		defaultMessage: 'Failed to download update: no version available',
	},
	updateInstalledToastTitle: {
		id: 'app.update.complete-toast.title',
		defaultMessage: 'Version {version} was successfully installed!',
	},
	updateInstalledToastText: {
		id: 'app.update.complete-toast.text',
		defaultMessage: 'Click here to view the changelog.',
	},
	authUnreachableHeader: {
		id: 'app.auth-servers.unreachable.header',
		defaultMessage: 'Cannot reach authentication servers',
	},
	authUnreachableBody: {
		id: 'app.auth-servers.unreachable.body',
		defaultMessage:
			'Minecraft authentication servers may be down right now. Check your internet connection and try again later.',
	},
	home: {
		id: 'app.nav.home',
		defaultMessage: 'Home',
	},
	screenshots: {
		id: 'app.nav.screenshots',
		defaultMessage: 'Screenshots',
	},
	createNewInstance: {
		id: 'app.nav.create-new-instance',
		defaultMessage: 'Create new instance',
	},
	modrinthAccount: {
		id: 'app.nav.modrinth-account',
		defaultMessage: 'Modrinth account',
	},
	viewProfile: {
		id: 'app.nav.view-profile',
		defaultMessage: 'View profile',
	},
	addFriend: {
		id: 'friends.action.add-friend',
		defaultMessage: 'Add a friend',
	},
	signInToModrinthAccount: {
		id: 'app.nav.sign-in-to-modrinth-account',
		defaultMessage: 'Sign into Modrinth',
	},
	loadingProfile: {
		id: 'app.nav.loading-profile',
		defaultMessage: 'Loading profile...',
	},
	addAccount: {
		id: 'app.nav.add-account',
		defaultMessage: 'Add account',
	},
	removeAccount: {
		id: 'app.nav.remove-account',
		defaultMessage: 'Remove account',
	},
	restarting: {
		id: 'app.restarting',
		defaultMessage: 'Restarting...',
	},
})

/** At startup, and again when another window changes them. */
async function applyAppSettings(settings) {
	if (settings.locale && i18n.global.locale.value !== settings.locale) {
		await setLocale(settings.locale)
	}
	appSettings.appZoom = settings.app_zoom
	Object.assign(appSettings.featureFlags, settings.feature_flags)
	appSettings.nativeDecorations = settings.native_decorations
	appTheme.preferred = settings.theme
	appTheme.advancedRendering = settings.advanced_rendering
	appTheme.syncAcrossDevices = settings.sync_theme_across_devices
	appSettings.syncBehaviorAcrossDevices = settings.sync_behavior_across_devices
	appSettings.syncFeaturesAcrossDevices = settings.sync_features_across_devices
	appSettings.hideNametagSkinsPage = settings.hide_nametag_skins_page
	appSettings.toggleSidebar = settings.toggle_sidebar
	appSettings.showFilesTabInInstances = settings.show_files_tab_in_instances
	appSettings.showWorldsTabInInstances = settings.show_worlds_tab_in_instances
	appSettings.showScreenshotsTabInInstances = settings.show_screenshots_tab_in_instances
	appSettings.showSkinSelectorInSidebar = settings.show_skin_selector_in_sidebar
	appSettings.refocusOnGameClose = settings.refocus_on_game_close
	appSettings.compactInstanceCards = settings.compact_instance_cards
	appSettings.showPlayTime = settings.show_play_time
	appSettings.warnOnUnknownModpacks = settings.warn_on_unknown_modpacks
	appSettings.skipNonEssentialWarnings = settings.skip_non_essential_warnings
	appSettings.showJumpIn = settings.show_jump_in
	appSettings.alwaysShowCopyDetails = settings.always_show_copy_details
	appSettings.hideInstalledModpacks = settings.hide_installed_modpacks
	appSettings.advancedFiltersCollapsed = settings.advanced_filters_collapsed
	appSettings.dismissedPhotosensitivityFilterWarning =
		settings.dismissed_photosensitivity_filter_warning
	appSettings.friendsActiveCollapsed = settings.friends_active_collapsed
	appSettings.friendsOnlineCollapsed = settings.friends_online_collapsed
	appSettings.friendsOfflineCollapsed = settings.friends_offline_collapsed
	appSettings.friendsPendingCollapsed = settings.friends_pending_collapsed
	appSettings.friendsRequestsCollapsed = settings.friends_requests_collapsed
	appSettings.devMode = settings.developer_mode
}

async function setupApp() {
	traceStartupStep('Refresh startup credentials', fetchCredentials)
	tags.initialize()
	await traceStartupStep('Initialize onboarding checklist', () => onboardingChecklist.initialize())

	const startupSettings = await traceStartupStep('Read startup settings', getSettings)

	const [maximized, fullscreen, osName, dev, version] = await traceStartupStep(
		'Read window and system state',
		() =>
			Promise.all([
				getCurrentWindow().isMaximized(),
				getCurrentWindow().isFullscreen(),
				getOS(),
				isDev(),
				getVersion(),
				traceStartupStep('Apply startup settings', () => applyAppSettings(startupSettings)),
			]),
	)
	isMaximized.value = maximized
	isFullscreen.value = fullscreen
	os.value = osName
	isDevEnvironment.value = dev
	if (os.value !== 'MacOS') {
		await traceStartupStep('Apply window decorations', () =>
			getCurrentWindow().setDecorations(startupSettings.native_decorations),
		)
	}
	onChangeElsewhere('app-settings', async () => {
		const settings = await getSettings()
		queryClient.setQueryData(appSettingsKeys.all, settings)
		await applyAppSettings(settings)
	})
	onChangeElsewhere('accounts', async () => {
		await fetchCredentials()
		await queryClient.invalidateQueries()
	})
	await initPlusSettings()
	if (!isPageWindow) restoreLastPage(router)
	stateInitialized.value = true
	debugStartup('App state initialized')
	await traceStartupStep('Render initialized app', nextTick)
	if (!isPageWindow) {
		await newUpdateModal.value?.notifyForVersion(
			version,
			startupSettings.pending_update_toast_for_version,
		)
	}

	await traceStartupStep('Register window resize listener', () =>
		getCurrentWindow().onResized(async () => {
			isMaximized.value = await getCurrentWindow().isMaximized()
			isFullscreen.value = await getCurrentWindow().isFullscreen()
		}),
	)

	const osType = await traceStartupStep('Read operating system type', async () => type())
	if (osType === 'macos') {
		document.getElementsByTagName('html')[0].classList.add('mac')
	} else {
		document.getElementsByTagName('html')[0].classList.add('windows')
	}

	if (isPageWindow) return
	traceStartupStep('Read opening command', get_opening_command).then(handleCommand)

	if (startupSettings.pending_update_toast_for_version !== null) {
		const settings = await traceStartupStep(
			'Read settings to clear update notification',
			getSettings,
		)
		settings.pending_update_toast_for_version = null
		await traceStartupStep('Clear update notification', () => setSettings(settings))
	}
}

const stateFailed = ref(false)
const {
	loading,
	canNavigateBack,
	canNavigateForward,
	onboardingPageReady,
	onSuspensePending,
	onSuspenseResolve,
} = useRouteLoading({ stateInitialized, stateFailed })
useSharedInstanceLockSync()
provideLoadingState(loading)
// A pop-out has no splash screen: it shows once the app is ready, and its page loads inside.
// A spare stays hidden until the main window gives it a page.
if (isPageWindow) {
	const stop = watch(
		[stateInitialized, stateFailed],
		([initialized, failed]) => {
			if (!initialized && !failed) return
			loading.setEnabled(true)
			if (!startedAsSpare()) invoke('show_window')
			else if (failed) getCurrentWindow().destroy()
			else waitAsSpare(router).catch(handleError)
			stop()
		},
		{ flush: 'post' },
	)
}

traceStartupStep('Initialize backend state', () => initialize_state(appEventChannel))
	.then(() => {
		traceStartupStep('Initialize frontend state', setupApp).catch((err) => {
			stateFailed.value = true
			console.error(err)
			error.showError(err, null, false, 'state_init')
		})
	})
	.catch((err) => {
		stateFailed.value = true
		console.error('Failed to initialize app', err)
		error.showError(err, null, false, 'state_init')
	})

// The window-state plugin saves window positions on exit; see window-controls.vue.
const handleClose = () => getCurrentWindow().close()

const queryClient = useQueryClient()

const error = useError()
const errorModal = ref()
const minecraftAuthErrorModal = ref()
const minecraftRequiredModal = ref()

const contentInstall = createContentInstall({ router, handleError, appEvents })
provideContentInstall(contentInstall)
const {
	instances: contentInstallInstances,
	loaders: contentInstallAllLoaders,
	compatibleLoaders: contentInstallLoaders,
	gameVersions: contentInstallGameVersions,
	loading: contentInstallLoading,
	defaultTab: contentInstallDefaultTab,
	preferredLoader: contentInstallPreferredLoader,
	preferredGameVersion: contentInstallPreferredGameVersion,
	releaseGameVersions: contentInstallReleaseGameVersions,
	projectInfo: contentInstallProjectInfo,
	handleInstallToInstance,
	handleCreateAndInstall,
	prepareNewInstance,
	handleNavigate: handleContentInstallNavigate,
	handleCancel: handleContentInstallCancel,
	setContentInstallModal,
	setModpackAlreadyInstalledModal: setContentInstallModpackAlreadyInstalledModal,
	handleModpackDuplicateCreateAnyway: handleContentInstallModpackDuplicateCreateAnyway,
	handleModpackDuplicateGoToInstance: handleContentInstallModpackDuplicateGoToInstance,
	setIncompatibilityWarningModal: setContentIncompatibilityWarningModal,
	incompatibilityWarningMode: contentInstallIncompatibilityWarningMode,
	incompatibilityWarningVersions: contentInstallIncompatibilityWarningVersions,
	incompatibilityWarningCurrentGameVersion: contentInstallIncompatibilityWarningCurrentGameVersion,
	incompatibilityWarningCurrentLoader: contentInstallIncompatibilityWarningCurrentLoader,
	incompatibilityWarningProjectType: contentInstallIncompatibilityWarningProjectType,
	incompatibilityWarningProjectIconUrl: contentInstallIncompatibilityWarningProjectIconUrl,
	incompatibilityWarningProjectName: contentInstallIncompatibilityWarningProjectName,
	incompatibilityWarningMessage: contentInstallIncompatibilityWarningMessage,
	incompatibilityWarningInstalling: contentInstallIncompatibilityWarningInstalling,
	handleIncompatibilityWarningInstall: handleContentInstallIncompatibilityWarningInstall,
	handleIncompatibilityWarningCancel: handleContentInstallIncompatibilityWarningCancel,
} = contentInstall

async function prepareCreationProjectInstall(projectId, projectType) {
	if (projectType === 'modpack') {
		await contentInstall.install(
			projectId,
			null,
			null,
			'CreationModalProject',
			undefined,
			(instanceId) => void router.push(`/instance/${encodeURIComponent(instanceId)}`),
		)
		return null
	}

	await prepareNewInstance(projectId)
	const info = contentInstallProjectInfo.value
	if (!info) throw new Error(`Project information is unavailable: '${projectId}'`)

	return {
		projectId,
		title: info.title,
		iconUrl: info.iconUrl,
		link: info.link,
		owner: info.owner,
		compatibleLoaders: [...contentInstallLoaders.value],
		gameVersions: [...contentInstallGameVersions.value],
		releaseGameVersions: new Set(contentInstallReleaseGameVersions.value),
	}
}

const serverInstall = createServerInstall({
	router,
	handleError,
	popupNotificationManager,
	appEvents,
})
provideServerInstall(serverInstall)
const {
	setInstallToPlayModal: setServerInstallToPlayModal,
	setUpdateToPlayModal: setServerUpdateToPlayModal,
	setAddServerToInstanceModal: setServerAddServerToInstanceModal,
	playServerProject,
} = serverInstall

const modInstallModal = ref()
const modpackAlreadyInstalledModal = ref()
const contentInstallModpackAlreadyInstalledModal = ref()
const addServerToInstanceModal = ref()
const incompatibilityWarningModal = ref()
const installToPlayModal = ref()
const sharedInstanceInviteHandler = ref()
const sharedInstanceLockNotice = ref()
const updateToPlayModal = ref()

const modrinthLoginModal = ref()
const appSettingsModal = ref()
const newUpdateModal = ref()
const curseforgeModpackInstall = ref(null)
provideModpackInstall(curseforgeModpackInstall)

const { namesReplaced, shownName } = usePrivacy()

const settingsActions = provideSettingsActions({
	openSettings: () => appSettingsModal.value?.show(),
	openProfile: () => appSettingsModal.value?.showProfile(),
	openFeatureFlags: () => appSettingsModal.value?.showFeatureFlags(),
	openSyncedOptions: () => appSettingsModal.value?.showSyncedOptions(),
	openInstanceDefaults: (tab) => appSettingsModal.value?.showInstanceDefaults(tab),
	openApiConfiguration: () => appSettingsModal.value?.showApiConfiguration(),
})

watch(incompatibilityWarningModal, (modal) => {
	if (modal) {
		setContentIncompatibilityWarningModal(modal)
	}
})

const authProvider = setupAuthProvider(credentials, async (_redirectPath, flow, options) => {
	if (options?.showModal === false) {
		await signIn(flow)
	} else {
		await requestSignIn(flow)
	}
})

const userPreferences = setupAppUserPreferencesProvider(authProvider, notificationManager)
let userPreferencesSync = Promise.resolve()

watch(
	[userPreferences.preferences, stateInitialized],
	([preferences, initialized]) => {
		if (!preferences || !initialized) return

		userPreferencesSync = userPreferencesSync
			.then(async () => {
				const settings = await getSettings()
				const selectedTheme = preferences.appearance.auto ? 'system' : preferences.appearance.theme
				const userId = credentials.value?.user_id ?? credentials.value?.user?.id
				if (userId) {
					rememberAccountAppearance(userId, preferences.appearance)
				}
				if (appTheme.syncAcrossDevices && isDarkTheme(preferences.appearance.theme)) {
					appTheme.preferredDark = preferences.appearance.theme
				}
				const locale = preferences.localization.locale
				const behavior = preferences.behavior
				let settingsChanged = false

				if (appTheme.syncAcrossDevices && appTheme.preferred !== selectedTheme) {
					appTheme.preferred = selectedTheme
				}
				if (i18n.global.locale.value !== locale) {
					await setLocale(locale)
				}

				if (appTheme.syncAcrossDevices && settings.theme !== selectedTheme) {
					settings.theme = selectedTheme
					settingsChanged = true
				}
				if (settings.locale !== locale) {
					settings.locale = locale
					settingsChanged = true
				}

				if (behavior && appSettings.syncBehaviorAcrossDevices) {
					const behaviorSettings = {
						refocus_on_game_close: 'refocusOnGameClose',
						compact_instance_cards: 'compactInstanceCards',
						show_play_time: 'showPlayTime',
						warn_on_unknown_modpacks: 'warnOnUnknownModpacks',
						skip_non_essential_warnings: 'skipNonEssentialWarnings',
					}
					for (const [key, stateKey] of Object.entries(behaviorSettings)) {
						const value = behavior[key] ?? settings[key]
						appSettings[stateKey] = value
						if (settings[key] !== value) {
							settings[key] = value
							settingsChanged = true
						}
					}

					appSettings.toggleSidebar = behavior.hide_right_sidebar
					appSettings.hideNametagSkinsPage = behavior.hide_nametag

					if (settings.hide_on_process_start !== behavior.minimize_app) {
						settings.hide_on_process_start = behavior.minimize_app
						settingsChanged = true
					}
					if (settings.toggle_sidebar !== behavior.hide_right_sidebar) {
						settings.toggle_sidebar = behavior.hide_right_sidebar
						settingsChanged = true
					}
					if (settings.hide_nametag_skins_page !== behavior.hide_nametag) {
						settings.hide_nametag_skins_page = behavior.hide_nametag
						settingsChanged = true
					}
				}

				if (behavior && appSettings.syncFeaturesAcrossDevices) {
					const featureSettings = {
						show_jump_in: 'showJumpIn',
						show_files_tab_in_instances: 'showFilesTabInInstances',
						show_worlds_tab_in_instances: 'showWorldsTabInInstances',
						show_screenshots_tab_in_instances: 'showScreenshotsTabInInstances',
						show_skin_selector_in_sidebar: 'showSkinSelectorInSidebar',
					}
					for (const [key, stateKey] of Object.entries(featureSettings)) {
						const value = behavior[key] ?? settings[key]
						appSettings[stateKey] = value
						if (settings[key] !== value) {
							settings[key] = value
							settingsChanged = true
						}
					}
					if (typeof behavior.quick_instance_count === 'number') {
						quickInstances.setLimit(behavior.quick_instance_count)
					}

					const showAllScreenshots = behavior.show_all_screenshots
					if (typeof showAllScreenshots === 'boolean') {
						const globalSyncedOptions =
							globalSyncedOptionsQuery.data.value ??
							(await queryClient.fetchQuery(globalSyncedOptionsQueryOptions()))
						if (globalSyncedOptions.screenshots !== showAllScreenshots) {
							const updatedGlobalSyncedOptions = await set_global_synced_option(
								'screenshots',
								showAllScreenshots,
							)
							queryClient.setQueryData(syncedOptionsKeys.global, updatedGlobalSyncedOptions)
							await queryClient.invalidateQueries({ queryKey: screenshotKeys.all })
						}
					}
				}

				if (settingsChanged) {
					await setSettings(settings)
					queryClient.setQueryData(appSettingsKeys.all, settings)
				}
			})
			.catch(handleError)
	},
	{ immediate: true },
)

async function validateSession(sessionToken) {
	try {
		const response = await tauriFetch(`${config.labrinthBaseUrl}/v2/user`, {
			method: 'GET',
			headers: { Authorization: sessionToken },
		})
		if (response.status === 401) return 'invalid'
		if (response.ok) return 'valid'
		return 'unknown'
	} catch {
		return 'unknown'
	}
}

async function fetchCredentials() {
	const isStartupCheck = !startupCredentialsChecked
	startupCredentialsChecked = true
	const hadSession = !!credentials.value?.session
	const refreshId = ++credentialsRefreshId
	credentials.value = undefined

	const creds = await traceStartupStep('Read stored credentials', getCreds).catch(handleError)
	if (refreshId !== credentialsRefreshId) return
	if (!creds && hadSession) clearLiveNotifications()

	if (creds && creds.user_id) {
		const validation = creds.session
			? await traceStartupStep('Validate stored session', () => validateSession(creds.session))
			: null
		if (validation && isStartupCheck) {
			reportSessionValidation(validation).catch(() => {})
		}
		if (validation === 'invalid') {
			if (refreshId !== credentialsRefreshId) return

			clearLiveNotifications()
			await removeUser(creds.user_id, true).catch(handleError)
			if (refreshId !== credentialsRefreshId) return

			credentials.value = null
			liveNotificationsEnabled = false
			await fetchStoredModrinthAccounts()
			return
		}
		creds.user = await traceStartupStep('Fetch signed-in user', () =>
			get_user(creds.user_id, 'bypass').catch(() => get_user(creds.user_id)),
		).catch(handleError)
		if (refreshId !== credentialsRefreshId) return
	}
	rememberPrivateNames([creds?.user?.username, creds?.user?.email])
	credentials.value = creds ?? null
	liveNotificationsEnabled = !!creds?.session
	await traceStartupStep('Load stored account profiles', fetchStoredModrinthAccounts)
}

async function signIn(flow = 'sign-in', addAccount = false) {
	try {
		await login(flow, addAccount)
		await fetchCredentials()
	} catch (error) {
		if (error?.code === 'login_canceled') {
			// user closed the login window
		} else {
			handleError(error)
		}
	}
}

async function requestSignIn(flow = 'sign-in', addAccount = false) {
	const reusableAccount = getReusableStoredAccount(
		{ flow, addAccount, hasSession: !!credentials.value?.session },
		storedModrinthAccounts.value,
	)
	if (reusableAccount) {
		await switchModrinthAccount(reusableAccount)
		return
	}

	await modrinthLoginModal.value?.showSigningIn(flow, addAccount)
}

async function requestModrinthAuth(flow = 'sign-in', addAccount = false) {
	await signIn(flow, addAccount)
	return !!credentials.value?.session
}

async function logOut() {
	if (!credentials.value?.user) return
	await completeAccountSwitch(() => logout())
}

async function fetchStoredModrinthAccounts() {
	const all = (await getAllCreds().catch(handleError)) ?? []
	const ids = all.map((account) => account.user_id)
	const users = ids.length ? ((await get_user_many(ids).catch(handleError)) ?? []) : []
	const usersById = new Map(users.map((user) => [user.id, user]))

	rememberPrivateNames(users.map((user) => user.username))
	storedModrinthAccounts.value = all.map((account) => ({
		...account,
		user: usersById.get(account.user_id) ?? {
			id: account.user_id,
			username: account.user_id,
			avatar_url: null,
			role: 'developer',
		},
	}))
}

const accountSwitcherAccounts = computed(() => {
	const currentId = credentials.value?.session ? credentials.value.user_id : null

	return storedModrinthAccounts.value.map((account) => ({
		...account,
		optionId: `account-${account.user_id}`,
		current: account.user_id === currentId,
	}))
})

const profileButtonTooltip = computed(() => {
	if (credentials.value === undefined) return formatMessage(messages.loadingProfile)
	if (credentials.value?.user) return formatMessage(messages.modrinthAccount)
	return formatMessage(messages.signInToModrinthAccount)
})

const accountSwitcherOptions = computed(() => [
	...accountSwitcherAccounts.value.map((account) => ({
		id: account.optionId,
		label: shownName(account.user.username, accountSwitcherAccounts.value.indexOf(account)),
		selected: account.current,
		action: () => switchModrinthAccount(account),
		trailingAction: {
			label: formatMessage(messages.removeAccount),
			icon: XIcon,
			color: 'red',
			action: () => forgetModrinthAccount(account.user_id),
		},
	})),
	{
		type: 'divider',
	},
	{
		id: 'add-account',
		label: formatMessage(messages.addAccount),
		icon: PlusIcon,
		action: () => requestSignIn('sign-in', true),
	},
])

const isSwitchingAccount = ref(false)

async function persistAppearanceTheme(appearance) {
	const selectedTheme = appearance.auto ? 'system' : appearance.theme
	appTheme.applyAccountAppearance(appearance)
	const settings = await getSettings()
	if (settings.theme !== selectedTheme) {
		settings.theme = selectedTheme
		await setSettings(settings)
	}
}

async function completeAccountSwitch(task) {
	isSwitchingAccount.value = true
	await nextTick()
	try {
		await task()
		window.location.reload()
	} catch (error) {
		isSwitchingAccount.value = false
		handleError(error)
	}
}

async function switchModrinthAccount(account) {
	if (account.current) return

	const cached = getAccountAppearance(account.user_id)
	if (cached) await persistAppearanceTheme(cached)
	await nextTick()

	await completeAccountSwitch(async () => {
		await setActive(account.user_id)
		if (cached) return

		try {
			const preferences = await get_user_preferences(account.user_id)
			rememberAccountAppearance(account.user_id, preferences.appearance)
			await persistAppearanceTheme(preferences.appearance)
			await nextTick()
		} catch {
			// no saved appearance for this account
		}
	})
}

async function forgetModrinthAccount(userId) {
	const isCurrent = credentials.value?.user_id === userId && !!credentials.value?.session
	if (isCurrent) {
		await completeAccountSwitch(() => removeUser(userId))
		return
	}

	await removeUser(userId).catch(handleError)
	await fetchStoredModrinthAccounts()
}

const modrinthAccountMenuOptions = computed(() => [
	{
		id: 'view-profile',
		label: formatMessage(messages.viewProfile),
		icon: UserIcon,
		action: () => router.push(`/user/${encodeURIComponent(credentials.value.user.username)}`),
	},
	{
		id: 'add-friend',
		label: formatMessage(messages.addFriend),
		icon: UserPlusIcon,
		action: () => sidebar.value?.showAddFriendModal(),
	},
	{
		id: 'flags',
		label: formatMessage(commonSettingsMessages.featureFlags),
		icon: ToggleRightIcon,
		shown: appSettings.devMode,
		action: settingsActions.openFeatureFlags,
	},
	{
		type: 'divider',
	},
	{
		id: 'switch-account',
		label: formatMessage(commonMessages.switchAccountButton),
		icon: ArrowLeftRightIcon,
		type: 'submenu',
		options: accountSwitcherOptions.value,
	},
	{
		id: 'sign-out',
		label: formatMessage(commonMessages.signOutButton),
		icon: LogOutIcon,
		tone: 'red',
		action: () => logOut(),
	},
])

onMounted(() => {
	if (!isPageWindow) invoke('show_window')

	error.setErrorModal(errorModal.value)
	error.setMinecraftAuthErrorModal(minecraftAuthErrorModal.value)
	error.setMinecraftRequiredModal(minecraftRequiredModal.value)

	setContentIncompatibilityWarningModal(incompatibilityWarningModal.value)
	setContentInstallModal(modInstallModal.value)
	setContentInstallModpackAlreadyInstalledModal(contentInstallModpackAlreadyInstalledModal.value)
	setModpackAlreadyInstalledModal(modpackAlreadyInstalledModal.value)
	setServerAddServerToInstanceModal(addServerToInstanceModal.value)
	setServerInstallToPlayModal(installToPlayModal.value)
	setServerUpdateToPlayModal(updateToPlayModal.value)
})

const sidebar = ref(null)
provideMinecraftAccounts(computed(() => sidebar.value?.minecraftAccounts ?? null))

if (!isPageWindow) {
	useAppEvent('command', handleCommand, appEvents)
	useAppEvent('notification', handleLiveNotification, appEvents)
}

async function handleLiveNotification(notification) {
	if (!liveNotificationsEnabled || !notification?.body || notification.read) return
	if (await sharedInstanceInviteHandler.value?.handleNotification(notification)) return
	await sharedInstanceLockNotice.value?.handleNotification(notification)
}

function clearLiveNotifications() {
	liveNotificationsEnabled = false
	sharedInstanceInviteHandler.value?.clearNotifications()
	sharedInstanceLockNotice.value?.clearNotifications()
}

async function handleCommand(e) {
	if (!e) return

	if (e.event === 'RunMRPack') {
		await installPackFile(e.path).catch(handleError)
	} else if (e.event === 'LaunchInstance') {
		const instance = await getInstance(e.id).catch(handleError)
		if (!instance || instance.launch_blocked) return

		if (e.server) {
			await startJoinServer(e.id, e.server).catch(handleError)
		} else if (e.singleplayer_world) {
			await startJoinSingleplayerWorld(e.id, e.singleplayer_world).catch(handleError)
		} else {
			await run(e.id).catch(handleError)
		}
	} else if (e.event === 'InstallSharedInstanceInvite') {
		await sharedInstanceInviteHandler.value?.installFromInviteId(e.invite_id)
	} else if (e.event === 'InstallServer') {
		await router.push(`/project/${e.id}`)
		await playServerProject(e.id).catch(handleError)
	} else if (e.event === 'InstallVersion') {
		const version = await get_version(e.id, 'must_revalidate').catch(handleError)
		if (version) {
			await contentInstall
				.install(version.project_id, version.id, null, 'URLConfirmModal', undefined, undefined, {
					showProjectInfo: true,
				})
				.catch(handleError)
		}
	} else {
		await contentInstall
			.install(e.id, null, null, 'URLConfirmModal', undefined, undefined, { showProjectInfo: true })
			.catch(handleError)
	}
}

const appUpdateDownload = {
	progress: appUpdateState.progress,
	version: ref(),
}
let unlistenUpdateDownload

const {
	metered,
	finishedDownloading,
	downloading,
	restarting,
	availableUpdate,
	updateSize,
	updatesEnabled,
} = appUpdateState
let delayedUpdatePopupTimeout = null

const updatePopupMessages = defineMessages({
	updateAvailable: {
		id: 'app.update-popup.title',
		defaultMessage: 'Update available',
	},
	downloadComplete: {
		id: 'app.update-popup.download-complete',
		defaultMessage: 'Download complete',
	},
	meteredBody: {
		id: 'app.update-popup.body.metered',
		defaultMessage: `Pawrinth v{version} is available now! Since you're on a metered network, we didn't automatically download it.`,
	},
	downloadedBody: {
		id: 'app.update-popup.body.download-complete',
		defaultMessage: `Pawrinth v{version} has finished downloading. Reload to update now, or automatically when you close Pawrinth.`,
	},
	linuxBody: {
		id: 'app.update-popup.body.linux',
		defaultMessage:
			'Pawrinth v{version} is available. Use your package manager to update for the latest features and fixes!',
	},
	reload: {
		id: 'app.update-popup.reload',
		defaultMessage: 'Reload to update',
	},
	download: {
		id: 'app.update-popup.download',
		defaultMessage: 'Download ({size})',
	},
	changelog: {
		id: 'app.update-popup.changelog',
		defaultMessage: 'Changelog',
	},
})

function clearDelayedUpdatePopup() {
	if (delayedUpdatePopupTimeout !== null) {
		clearTimeout(delayedUpdatePopupTimeout)
		delayedUpdatePopupTimeout = null
	}
}

function getCurrentUpdatePromptStage() {
	return finishedDownloading.value ? 'downloaded' : 'available'
}

function scheduleDelayedUpdatePopup() {
	clearDelayedUpdatePopup()

	const version = availableUpdate.value?.version
	if (!version) {
		return
	}

	const nextPopupTime = getNextAppUpdatePopupTime(version, getCurrentUpdatePromptStage())
	if (nextPopupTime === null) {
		return
	}

	const delay = nextPopupTime - Date.now()
	if (delay <= 0) {
		showDelayedUpdatePopup()
		return
	}

	delayedUpdatePopupTimeout = setTimeout(showDelayedUpdatePopup, Math.min(delay, 2_147_483_647))
}

function showDelayedUpdatePopup() {
	const update = availableUpdate.value
	if (!update) {
		return
	}

	const stage = getCurrentUpdatePromptStage()
	const nextPopupTime = getNextAppUpdatePopupTime(update.version, stage)
	if (nextPopupTime === null) {
		return
	}

	if (Date.now() < nextPopupTime) {
		scheduleDelayedUpdatePopup()
		return
	}

	if (metered.value && !finishedDownloading.value) {
		addPopupNotification({
			contentType: 'standard',
			title: formatMessage(updatePopupMessages.updateAvailable),
			text: formatMessage(updatePopupMessages.meteredBody, { version: update.version }),
			type: 'info',
			autoCloseMs: null,
			buttons: [
				{
					label: formatMessage(updatePopupMessages.download, {
						size: formatBytes(updateSize.value ?? 0),
					}),
					action: () => downloadAvailableAppUpdate(),
					color: 'brand',
				},
				{
					label: formatMessage(updatePopupMessages.changelog),
					action: () => openAppUpdateChangelog(),
					keepOpen: true,
				},
			],
		})
	} else if (finishedDownloading.value) {
		addPopupNotification({
			contentType: 'standard',
			title: formatMessage(updatePopupMessages.downloadComplete),
			text: formatMessage(updatePopupMessages.downloadedBody, {
				version: update.version,
			}),
			type: 'success',
			autoCloseMs: null,
			buttons: [
				{
					label: formatMessage(updatePopupMessages.reload),
					action: () => installAvailableAppUpdate(),
					color: 'brand',
				},
				{
					label: formatMessage(updatePopupMessages.changelog),
					action: () => openAppUpdateChangelog(),
					keepOpen: true,
				},
			],
		})
	} else {
		scheduleDelayedUpdatePopup()
		return
	}

	markAppUpdatePopupShown(update.version, stage)
}

async function checkUpdates() {
	if (!(await areUpdatesEnabled())) {
		console.log('Skipping update check as updates are disabled in this build or environment')
		updatesEnabled.value = false

		if (os.value === 'Linux' && !isDevEnvironment.value) {
			checkLinuxUpdates()
			setInterval(checkLinuxUpdates, 5 * 60 * 1000)
		}
		return
	}

	async function performCheck() {
		const update = await invoke('plugin:updater|check')
		if (!update) {
			console.log('No update available')
			return
		}

		const isExistingUpdate = update.version === availableUpdate.value?.version

		if (isExistingUpdate) {
			console.log('Update is already known')
			scheduleDelayedUpdatePopup()
			return
		}

		appUpdateDownload.progress.value = 0
		finishedDownloading.value = false
		downloading.value = false
		updateSize.value = null
		availableUpdate.value = update

		console.log(`Update ${update.version} is available.`)

		metered.value = await isNetworkMetered()
		if (!metered.value) {
			console.log('Starting download of update')
			downloadUpdate(update)
		} else {
			console.log(`Metered connection detected, not auto-downloading update.`)
			markAppUpdateActionable(update.version)
			scheduleDelayedUpdatePopup()
		}

		getUpdateSize(update.rid).then((size) => (updateSize.value = size))
	}

	await performCheck()
	setTimeout(
		() => {
			checkUpdates()
		},
		5 /* min */ * 60 /* sec */ * 1000 /* ms */,
	)
}

async function checkLinuxUpdates() {
	try {
		const [response, currentVersion] = await Promise.all([
			fetch(PAWRINTH_UPDATES_URL),
			getVersion(),
		])
		const updates = await response.json()
		const latestVersion = updates?.version

		if (latestVersion && latestVersion !== currentVersion) {
			markAppUpdateActionable(latestVersion)
			const nextPopupTime = getNextAppUpdatePopupTime(latestVersion)
			if (nextPopupTime !== null && Date.now() >= nextPopupTime) {
				addPopupNotification({
					contentType: 'standard',
					title: formatMessage(updatePopupMessages.updateAvailable),
					text: formatMessage(updatePopupMessages.linuxBody, { version: latestVersion }),
					type: 'info',
					autoCloseMs: null,
				})
				markAppUpdatePopupShown(latestVersion)
			}
		}
	} catch (e) {
		console.error('Failed to check for updates:', e)
	}
}

async function downloadAvailableUpdate() {
	return downloadUpdate(availableUpdate.value)
}

async function downloadUpdate(versionToDownload) {
	if (!versionToDownload) {
		handleError(formatMessage(messages.updateDownloadMissingVersion))
		return
	}

	if (downloading.value || appUpdateDownload.progress.value !== 0) {
		console.error(`Update ${versionToDownload.version} already downloading`)
		return
	}

	console.log(`Downloading update ${versionToDownload.version}`)
	downloading.value = true

	try {
		enqueueUpdateForInstallation(versionToDownload.rid)
			.then(() => {
				downloading.value = false
				finishedDownloading.value = true
				unlistenUpdateDownload?.()
				unlistenUpdateDownload = null
				console.log('Finished downloading!')
				markAppUpdateActionable(versionToDownload.version, 'downloaded')
				scheduleDelayedUpdatePopup()
			})
			.catch((e) => {
				downloading.value = false
				appUpdateDownload.progress.value = 0
				handleError(e)
			})
		unlistenUpdateDownload = await subscribeToDownloadProgress(
			appEvents,
			appUpdateDownload,
			versionToDownload.version,
		)
	} catch (e) {
		downloading.value = false
		appUpdateDownload.progress.value = 0
		handleError(e)
	}
}

async function installUpdate() {
	restarting.value = true

	try {
		await setRestartAfterPendingUpdate(true)
	} catch (e) {
		restarting.value = false
		handleError(e)
		return
	}
	setTimeout(async () => {
		await handleClose()
	}, 250)
}

setAppUpdateActions({
	download: downloadAvailableUpdate,
	install: installUpdate,
	changelog: () => openUrl(PAWRINTH_RELEASES_URL),
})

async function openModrinthProjectLinkInApp(parsed) {
	const { slug, pathSuffix, url } = parsed
	const loadToken = loading.begin()
	try {
		const { id } = await tauriApiClient.labrinth.projects_v2.check(slug)
		const query = mergeUrlQuery(route.query, url)
		await router.push({
			path: `/project/${id}${pathSuffix}`,
			query,
			hash: url.hash || undefined,
		})
	} catch (err) {
		if (err instanceof ModrinthApiError && err.statusCode === 404) {
			openUrl(url.href)
		} else {
			handleError(err)
		}
	} finally {
		loading.end(loadToken)
	}
}

function handleClick(e) {
	let target = e.target
	while (target != null) {
		if (target.matches('a')) {
			if (
				target.href &&
				['http://', 'https://', 'mailto:', 'tel:'].some((v) => target.href.startsWith(v)) &&
				!target.classList.contains('router-link-active') &&
				!target.href.startsWith('http://localhost') &&
				!target.href.startsWith('https://tauri.localhost') &&
				!target.href.startsWith('http://tauri.localhost')
			) {
				const userPath = parse_modrinth_user_link(target.href)
				const parsed = parseModrinthLink(target.href)
				if (userPath) {
					void router.push(userPath)
				} else if (target.target !== '_blank' && parsed) {
					void openModrinthProjectLinkInApp(parsed)
				} else {
					openUrl(target.href)
				}
			}
			e.preventDefault()
			break
		}
		target = target.parentElement
	}
}

function handleContextMenu(event) {
	const target = event.target
	if (target instanceof Element) {
		if (target.closest('img, textarea, [contenteditable="true"]')) return
		const input = target.closest('input')
		if (
			input &&
			!['button', 'checkbox', 'radio', 'submit', 'reset', 'file', 'range'].includes(input.type)
		) {
			return
		}
	}

	const selection = window.getSelection()
	if (
		target instanceof Node &&
		selection &&
		!selection.isCollapsed &&
		selection.containsNode(target, true)
	) {
		return
	}

	event.preventDefault()
}

provideAppUpdateDownloadProgress(appUpdateDownload)
</script>

<template>
	<TooltipDirective />
	<SplashScreen v-if="!stateFailed && !isPageWindow" ref="splashScreen" data-tauri-drag-region />
	<div id="teleports"></div>
	<AccountSwitchOverlay :show="isSwitchingAccount" />
	<div
		v-if="stateInitialized"
		class="app-grid-layout relative"
		:class="{
			'disable-advanced-rendering': !appTheme.advancedRendering,
			'page-window': isPageWindow,
		}"
		:style="{ '--right-bar-width': SIDEBAR_WIDTH }"
	>
		<Transition name="fade">
			<div
				v-if="restarting"
				data-tauri-drag-region
				class="inset-0 fixed bg-black/80 backdrop-blur z-[200] flex items-center justify-center"
			>
				<span
					data-tauri-drag-region
					class="flex items-center gap-4 text-contrast font-semibold text-xl select-none cursor-default"
				>
					<RefreshCwIcon data-tauri-drag-region class="animate-spin w-6 h-6" />
					{{ formatMessage(messages.restarting) }}
				</span>
			</div>
		</Transition>
		<AppSettingsModal ref="appSettingsModal" />
		<NewUpdateModal ref="newUpdateModal" />
		<CurseforgeModpackInstall ref="curseforgeModpackInstall" />
		<WebsiteDownloadModal />
		<RequiredModsModal />
		<ServerConsoleModal />
		<QuickSearchModal
			:settings-tabs="appSettingsModal?.tabNames ?? []"
			:open-settings-tab="(index) => appSettingsModal?.showTab(index)"
		/>
		<Suspense>
			<ModrinthAccountRequiredModal ref="modrinthLoginModal" :request-auth="requestModrinthAuth" />
		</Suspense>
		<CreationFlowModal
			ref="installationModal"
			type="instance"
			:available-loaders="CREATION_LOADERS"
			:fixed-version-loaders="CREATION_FIXED_VERSION_LOADERS"
			show-snapshot-toggle
			:fetch-existing-instance-names="fetchExistingInstanceNames"
			:search-projects="searchProjects"
			:prepare-project-install="prepareCreationProjectInstall"
			:create-project-install="handleCreateAndInstall"
			:get-loader-manifest="getLoaderManifest"
			:randomize-instance-icon="randomizeCreationIcon"
			:customize-instance-icon="customizeCreationIcon"
			@create="handleCreate"
			@browse-modpacks="handleBrowseModpacks"
		/>
		<ServerOnboardingModal
			browse-path="/browse/modpack"
			:get-loader-manifest="getLoaderManifest"
			:navigate="(to) => router.push(to)"
			:page-ready="onboardingPageReady"
		/>
		<IconEditorModal
			ref="creationIconEditorModal"
			:config="creationGeneratedIcon?.config"
			@saved="onCreationIconSaved"
		/>
		<UnknownPackWarningModal ref="unknownPackWarningModal" />
		<InstanceActionModals ref="instanceActionModals" />
		<SharedInstanceModals ref="sharedInstanceModals" />
		<div
			v-if="!isPageWindow"
			class="app-grid-navbar bg-bg-raised flex flex-col p-[0.5rem] pt-0 gap-[0.25rem] w-[--left-bar-width]"
		>
			<WinterDrift />
			<NavButton
				v-tooltip.right="formatMessage(messages.home)"
				to="/"
				:is-primary="(route) => route.path === '/'"
			>
				<PlayIcon class="ml-0.5" />
			</NavButton>
			<NavButton
				v-tooltip.right="formatMessage(commonMessages.discoverContentLabel)"
				to="/browse/modpack"
				:is-primary="() => isDiscoverPage(route) && !route.query.i && !route.query.sid"
				:is-subpage="(route) => isDiscoverSubpage(route) && !route.query.i && !route.query.sid"
			>
				<CompassIcon />
			</NavButton>
			<NavButton
				v-if="appSettings.showSkinSelectorInSidebar"
				v-tooltip.right="formatMessage(appMessages.skinSelectorLabel)"
				to="/skins"
			>
				<ShirtIcon />
			</NavButton>
			<NavButton
				v-if="globalSyncedOptionsQuery.data.value?.screenshots"
				v-tooltip.right="formatMessage(messages.screenshots)"
				to="/screenshots"
			>
				<ImageIcon />
			</NavButton>
			<suspense>
				<QuickInstanceSwitcher>
					<NavButton
						v-tooltip.right="formatMessage(messages.createNewInstance)"
						:to="() => installationModal?.show()"
						:disabled="offline"
					>
						<PlusIcon />
					</NavButton>
				</QuickInstanceSwitcher>
			</suspense>
			<NavButton
				v-tooltip.right="formatMessage(commonMessages.settingsLabel)"
				:to="settingsActions.openSettings"
			>
				<SettingsIcon />
			</NavButton>
			<IconButton
				v-if="credentials === undefined"
				v-tooltip.right="profileButtonTooltip"
				type="quiet"
				size="xl"
				disabled
				class="pointer-events-none"
				:label="formatMessage(messages.loadingProfile)"
			>
				<SpinnerIcon class="animate-spin" />
			</IconButton>
			<TeleportOverflowMenu
				v-else-if="credentials?.user"
				v-tooltip.right="profileButtonTooltip"
				type="quiet"
				size="xl"
				:label="formatMessage(messages.modrinthAccount)"
				:options="modrinthAccountMenuOptions"
				placement="right-end"
				:distance="4"
				class="brightness-100 hover:!brightness-100 focus-visible:!brightness-100"
			>
				<Avatar
					:src="credentials?.user?.avatar_url"
					alt=""
					size="32px"
					circle
					no-shadow
					class="plus-private pointer-events-none !size-8"
				/>
				<template
					v-for="account in accountSwitcherAccounts"
					:key="account.user_id"
					#[account.optionId]
				>
					<Avatar
						:src="account.user.avatar_url"
						size="1.25rem"
						aria-hidden="true"
						circle
						class="plus-private"
					/>
					<span :class="{ 'plus-private': !namesReplaced }">{{
						shownName(account.user.username, accountSwitcherAccounts.indexOf(account))
					}}</span>
					<UserRoleIcon :role="account.user.role" />
				</template>
			</TeleportOverflowMenu>
			<TeleportOverflowMenu
				v-else-if="accountSwitcherAccounts.length > 0"
				v-tooltip.right="profileButtonTooltip"
				type="quiet"
				size="xl"
				:label="formatMessage(messages.signInToModrinthAccount)"
				:options="accountSwitcherOptions"
				placement="right-end"
				:distance="4"
			>
				<LogInIcon class="!text-brand" />
				<template
					v-for="account in accountSwitcherAccounts"
					:key="account.user_id"
					#[account.optionId]
				>
					<Avatar
						:src="account.user.avatar_url"
						size="1.25rem"
						aria-hidden="true"
						circle
						class="plus-private"
					/>
					<span :class="{ 'plus-private': !namesReplaced }">{{
						shownName(account.user.username, accountSwitcherAccounts.indexOf(account))
					}}</span>
					<UserRoleIcon :role="account.user.role" />
				</template>
			</TeleportOverflowMenu>
			<NavButton v-else v-tooltip.right="profileButtonTooltip" :to="() => requestSignIn()">
				<LogInIcon class="text-brand" />
			</NavButton>
		</div>
		<AppTitleBar
			:can-navigate-back="canNavigateBack"
			:can-navigate-forward="canNavigateForward"
			:show-sidebar-toggle="!forceSidebar && appSettings.toggleSidebar"
			:sidebar-toggled="sidebarToggled"
			@toggle-sidebar="sidebarToggled = !sidebarToggled"
		/>
	</div>
	<div
		v-if="stateInitialized"
		class="app-contents"
		:class="{
			'sidebar-enabled': sidebarVisible,
			'disable-advanced-rendering': !appTheme.advancedRendering,
			'page-window': isPageWindow,
		}"
		:style="{ '--right-bar-width': SIDEBAR_WIDTH }"
	>
		<WinterScene />
		<div class="app-viewport flex-grow router-view">
			<div
				class="loading-indicator-container h-8 fixed z-50 pointer-events-none"
				:style="{
					top: 'calc(var(--top-bar-height))',
					left: 'calc(var(--left-bar-width))',
					width: 'calc(100% - var(--left-bar-width) - var(--right-bar-width))',
				}"
			>
				<LoadingBar position="absolute" />
			</div>
			<div
				v-if="appSettings.featureFlags.page_path"
				class="absolute bottom-0 left-0 m-2 bg-tooltip-bg text-tooltip-text font-semibold rounded-full px-2 py-1 text-xs z-50"
			>
				{{ route.fullPath }}
			</div>
			<div
				id="background-teleport-target"
				class="absolute h-full -z-10 rounded-tl-[--radius-xl] overflow-hidden"
				:style="{
					width: 'calc(100% - var(--right-bar-width))',
				}"
			></div>
			<Admonition
				v-if="authUnreachable"
				type="warning"
				:header="formatMessage(messages.authUnreachableHeader)"
				class="m-6 mb-0"
			>
				{{ formatMessage(messages.authUnreachableBody) }}
			</Admonition>
			<RouterView v-slot="{ Component, route: viewRoute }">
				<template v-if="Component">
					<Suspense @pending="onSuspensePending" @resolve="onSuspenseResolve">
						<RouteScope :key="viewRoute.matched[0]?.path" :route="viewRoute">
							<component :is="Component"></component>
						</RouteScope>
					</Suspense>
				</template>
			</RouterView>
		</div>
		<AppSidebar
			ref="sidebar"
			:credentials="credentials"
			:visible="sidebarVisible"
			:page-only="isPageWindow"
			:request-sign-in="() => requestSignIn()"
			@create-instance="installationModal?.show()"
			@login-modrinth="signIn"
		/>
	</div>
	<PlusBackgroundLayer />
	<SetupWizard v-if="stateInitialized && !isPageWindow" />
	<I18nDebugPanel />
	<NotificationPanel
		:has-sidebar="sidebarVisible"
		:style="{ '--right-bar-width': SIDEBAR_WIDTH }"
	/>
	<PopupNotificationPanel :has-sidebar="sidebarVisible" />
	<ErrorModal ref="errorModal" />
	<MinecraftAuthErrorModal ref="minecraftAuthErrorModal" />
	<MinecraftRequiredModal ref="minecraftRequiredModal" />
	<ContentInstallModal
		ref="modInstallModal"
		:instances="contentInstallInstances"
		:loaders="contentInstallAllLoaders"
		:compatible-loaders="contentInstallLoaders"
		:game-versions="contentInstallGameVersions"
		:loading="contentInstallLoading"
		:default-tab="contentInstallDefaultTab"
		:preferred-loader="contentInstallPreferredLoader"
		:preferred-game-version="contentInstallPreferredGameVersion"
		:release-game-versions="contentInstallReleaseGameVersions"
		:project-info="contentInstallProjectInfo"
		:randomize-icon="randomizeCreationIcon"
		:customize-icon="customizeContentInstallIcon"
		@install="handleInstallToInstance"
		@create-and-install="handleCreateAndInstall"
		@navigate="handleContentInstallNavigate"
		@cancel="handleContentInstallCancel"
	/>
	<ModpackAlreadyInstalledModal
		ref="modpackAlreadyInstalledModal"
		@create-anyway="handleModpackDuplicateCreateAnyway"
		@go-to-instance="handleModpackDuplicateGoToInstance"
	/>
	<AddServerToInstanceModal ref="addServerToInstanceModal" />
	<ContentUpdaterModal
		ref="incompatibilityWarningModal"
		:mode="contentInstallIncompatibilityWarningMode"
		:versions="contentInstallIncompatibilityWarningVersions"
		:current-game-version="contentInstallIncompatibilityWarningCurrentGameVersion"
		:current-loader="contentInstallIncompatibilityWarningCurrentLoader"
		current-version-id=""
		:is-app="true"
		:project-type="contentInstallIncompatibilityWarningProjectType"
		:project-icon-url="contentInstallIncompatibilityWarningProjectIconUrl"
		:project-name="contentInstallIncompatibilityWarningProjectName"
		:warning="contentInstallIncompatibilityWarningMessage"
		:action-loading="contentInstallIncompatibilityWarningInstalling"
		@update="handleContentInstallIncompatibilityWarningInstall"
		@cancel="handleContentInstallIncompatibilityWarningCancel"
	/>
	<ModpackAlreadyInstalledModal
		ref="contentInstallModpackAlreadyInstalledModal"
		@create-anyway="handleContentInstallModpackDuplicateCreateAnyway"
		@go-to-instance="handleContentInstallModpackDuplicateGoToInstance"
	/>
	<SharedInstanceInviteHandler ref="sharedInstanceInviteHandler" />
	<SharedInstanceLockNotice ref="sharedInstanceLockNotice" />
	<InstallToPlayModal ref="installToPlayModal" :show-external-warnings="false" />
	<UpdateToPlayModal ref="updateToPlayModal" :show-external-warnings="false" />
</template>

<style scoped>
.app-grid-layout,
.app-contents {
	--top-bar-height: 3rem;
	--left-bar-width: 4rem;

	&.page-window {
		--left-bar-width: 0rem;
	}
}

.app-grid-layout {
	display: grid;
	grid-template: 'status status' 'nav dummy';
	grid-template-columns: auto 1fr;
	grid-template-rows: auto minmax(0, 1fr);
	position: relative;
	/*z-index: 0; */
	background-color: var(--color-raised-bg);
	height: 100vh;
}

.app-grid-navbar {
	grid-area: nav;
	min-height: 0;
	position: relative;
	z-index: 2;

	& > :deep(*) {
		flex-shrink: 0;
	}
}

[data-tauri-drag-region-exclude] {
	-webkit-app-region: no-drag;
}

.app-contents {
	position: absolute;
	z-index: 1;
	left: var(--left-bar-width);
	top: var(--top-bar-height);
	right: 0;
	bottom: 0;
	height: calc(100vh - var(--top-bar-height));
	background-color: var(--color-bg);
	border-top-left-radius: var(--radius-xl);

	display: grid;
	grid-template-columns: 1fr 0px;
	/* transition: grid-template-columns 0.4s ease-in-out; */

	&.sidebar-enabled {
		grid-template-columns: 1fr var(--right-bar-width);
	}
}

.loading-indicator-container {
	border-top-left-radius: var(--radius-xl);
	overflow: hidden;
}

.disable-advanced-rendering {
	&.app-contents::before {
		box-shadow: none;
	}

	& *,
	& :deep(*) {
		box-shadow: none !important;
		--tw-drop-shadow:;
	}
}

.app-viewport {
	flex-grow: 1;
	height: 100%;
	overflow: auto;
	overflow-x: hidden;
	overscroll-behavior: none;
	scrollbar-gutter: stable;
}

.app-contents::before {
	z-index: 30;
	content: '';
	position: fixed;
	left: var(--left-bar-width);
	top: var(--top-bar-height);
	right: calc(-1 * var(--left-bar-width));
	bottom: calc(-1 * var(--left-bar-width));
	border-radius: var(--radius-xl);
	box-shadow: 1px 1px 15px rgba(0, 0, 0, 0.1) inset;
	border-color: var(--surface-5);
	border-width: 1px;
	border-style: solid;
	pointer-events: none;
}

@keyframes pop {
	0% {
		scale: 0.5;
	}
	50% {
		opacity: 0.5;
	}
	100% {
		scale: 1.5;
	}
}

@media (prefers-reduced-motion: no-preference) {
	.nav-button-animated-enter-active {
		transition: all 0.5s cubic-bezier(0.15, 1.4, 0.64, 0.96);
	}

	.nav-button-animated-leave-active {
		transition: all 0.25s ease;
	}

	.nav-button-animated-enter-active {
		position: relative;
	}

	.nav-button-animated-enter-active::before {
		content: '';
		inset: 0;
		border-radius: 100vw;
		background-color: var(--color-brand-highlight);
		position: absolute;
		animation: pop 0.5s ease-in forwards;
		opacity: 0;
	}

	.nav-button-animated-enter-from {
		scale: 0.5;
		translate: -2rem 0;
		opacity: 0;
	}

	.nav-button-animated-leave-to {
		scale: 0.75;
		opacity: 0;
	}

	.fade-enter-active {
		transition: 0.25s ease-in-out;
	}

	.fade-enter-from {
		opacity: 0;
	}
}
</style>
<style>
.os-theme-dark,
.os-theme-light {
	--os-handle-bg: var(--color-scrollbar) !important;
	--os-handle-bg-hover: var(--color-scrollbar) !important;
	--os-handle-bg-active: var(--color-scrollbar) !important;
}

.windows {
	.fake-appbar {
		height: 2.5rem !important;
	}

	.info-card {
		right: 22rem;
	}

	.profile-card {
		right: 8rem;
	}
}
</style>
