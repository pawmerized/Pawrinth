<template>
	<ReadyTransition :pending="loading">
		<ContentPageLayout :highlighted-item-id="highlightedItemId">
			<template #page-actions>
				<IconButton
					v-tooltip="formatMessage(messages.updateHistory)"
					type="outlined"
					size="lg"
					:label="formatMessage(messages.updateHistory)"
					@click="updateHistoryModal?.show($event)"
				>
					<HistoryIcon aria-hidden="true" />
				</IconButton>
				<IconButton
					v-tooltip="formatMessage(messages.compare)"
					type="outlined"
					size="lg"
					:label="formatMessage(messages.compare)"
					@click="compareModal?.show($event)"
				>
					<ArrowLeftRightIcon aria-hidden="true" />
				</IconButton>
				<IconButton
					v-tooltip="formatMessage(messages.checkMods)"
					type="outlined"
					size="lg"
					:label="formatMessage(messages.checkMods)"
					@click="modCheckModal?.show($event)"
				>
					<ScanEyeIcon aria-hidden="true" />
				</IconButton>
				<IconButton
					v-if="hasModLoader"
					v-tooltip="formatMessage(messages.performance)"
					type="outlined"
					size="lg"
					:label="formatMessage(messages.performance)"
					:disabled="isInstanceBusy || isContentLocked"
					@click="performanceModal?.show($event)"
				>
					<GaugeIcon aria-hidden="true" />
				</IconButton>
				<IconButton
					v-if="hasModLoader"
					v-tooltip="formatMessage(messages.brokenMod)"
					type="outlined"
					size="lg"
					:label="formatMessage(messages.brokenMod)"
					:disabled="isInstanceBusy || isContentLocked"
					@click="brokenModModal?.show($event)"
				>
					<BugIcon aria-hidden="true" />
				</IconButton>
				<IconButton
					v-if="hasModLoader"
					v-tooltip="formatMessage(messages.versionCheck)"
					type="outlined"
					size="lg"
					:label="formatMessage(messages.versionCheck)"
					@click="versionCheckModal?.show($event)"
				>
					<ArrowBigUpDashIcon aria-hidden="true" />
				</IconButton>
			</template>
			<template #notices>
				<Admonition v-if="modSearch" type="info" :header="formatMessage(messages.searching)">
					<div class="flex flex-wrap items-center justify-between gap-2">
						<span>{{ formatMessage(messages.searchingText) }}</span>
						<Button @click="brokenModModal?.show()">
							<BugIcon />
							{{ formatMessage(messages.continueSearch) }}
						</Button>
					</div>
				</Admonition>
				<MissingFilesNotice
					v-if="curseforgePack?.missing.length"
					:pack="curseforgePack"
					@changed="refreshPack"
				/>
			</template>
			<template #modals="{ switchVersion }">
				<UpdateHistoryModal
					ref="updateHistoryModal"
					:instance-id="instance.id"
					:instance-busy="isInstanceBusy"
				/>
				<InstanceCompareModal ref="compareModal" :instance-id="instance.id" />
				<TechnicInstall ref="technicInstaller" />
				<CopyContentModal ref="copyContentModal" />
				<ModCheckModal
					ref="modCheckModal"
					:instance-id="instance.id"
					@changed="refreshContentState('must_revalidate')"
				/>
				<PerformanceModsModal
					ref="performanceModal"
					:instance-id="instance.id"
					@changed="refreshContentState('must_revalidate')"
				/>
				<BrokenModModal
					ref="brokenModModal"
					:instance-id="instance.id"
					@changed="onSearchChanged"
				/>
				<VersionCheckModal
					ref="versionCheckModal"
					:instance-id="instance.id"
					:game-version="instance.game_version"
				/>
				<SyncedContentModal ref="syncedContentModal" />
				<UnknownFileWarningModal
					ref="unknownFileWarningModal"
					mode="mod"
					:file-name="unknownFileName"
					:offer-sandbox="offerSandbox"
					@cancel="resolveUnknownFileWarning(false)"
					@continue="handleUnknownFileContinue"
					@sandbox="handleUnknownFileSandbox"
				/>
				<ManagedContentModal
					ref="managedContentModal"
					:header="managedContentModalHeader"
					:source-name="managed?.card.manager.name"
					:source-icon-url="managed?.card.manager.iconUrl"
					:enable-toggle="!isServerInstance && !isSharedMember && !isContentLocked"
					:action-disabled="isBlocking || isInstanceBusy"
					override-files
					:get-overflow-options="menu"
					:switch-version="
						isServerInstance || isSharedMember || isContentLocked ? undefined : switchVersion
					"
					@update:enabled="toggleManagedItem"
					@bulk:enable="(items) => toggleManagedItems(items, true)"
					@bulk:disable="(items) => toggleManagedItems(items, false)"
				/>
				<ConfirmDisableModal
					ref="managedDisableConfirmModal"
					:count="pendingManagedDisableItems.length"
					item-type="project"
					:warning="policy.disableWarning(pendingManagedDisableItems)"
					:action-disabled="isInstanceBusy"
					@disable="confirmManagedDisable"
				/>
				<ExportModal
					v-if="installedItems.length > 0 && !instance.quarantined"
					ref="exportModal"
					:instance="instance"
				/>
			</template>
		</ContentPageLayout>
	</ReadyTransition>
</template>

<script setup lang="ts">
import {
	ArrowBigUpDashIcon,
	ArrowLeftRightIcon,
	BugIcon,
	GaugeIcon,
	HistoryIcon,
	ScanEyeIcon,
} from '@modrinth/assets'
import {
	Admonition,
	Button,
	ConfirmDisableModal,
	ContentPageLayout,
	defineMessages,
	IconButton,
	ManagedContentModal,
	provideContentManager,
	ReadyTransition,
	UnknownFileWarningModal,
	useVIntl,
} from '@modrinth/ui'
import { computed, onMounted, ref } from 'vue'

import ExportModal from '@/components/ui/ExportModal.vue'
import SyncedContentModal from '@/components/ui/instance/SyncedContentModal.vue'
import { useInstanceContentManager } from '@/features/instances/content/use-instance-content-manager'
import MissingFilesNotice from '@/features/plus-content/missing-files-notice.vue'
import CopyContentModal from '@/features/plus-copy/copy-content-modal.vue'
import BrokenModModal from '@/features/plus-mods/broken-mod-modal.vue'
import ModCheckModal from '@/features/plus-mods/mod-check-modal.vue'
import PerformanceModsModal from '@/features/plus-mods/performance-mods-modal.vue'
import VersionCheckModal from '@/features/plus-mods/version-check-modal.vue'
import TechnicInstall from '@/features/plus-technic/technic-install.vue'
import InstanceCompareModal from '@/features/plus-updates/instance-compare-modal.vue'
import UpdateHistoryModal from '@/features/plus-updates/update-history-modal.vue'
import { type ModSearchStatus, plus_mod_search_current } from '@/helpers/plus'

const { formatMessage } = useVIntl()
const messages = defineMessages({
	updateHistory: { id: 'plus.content.update-history', defaultMessage: 'Update history' },
	compare: { id: 'plus.content.compare', defaultMessage: 'Compare' },
	checkMods: {
		id: 'plus.content.check-mods',
		defaultMessage: 'Check mods: recognise, find duplicates',
	},
	performance: { id: 'plus.content.performance', defaultMessage: 'Add performance mods' },
	brokenMod: { id: 'plus.content.broken-mod', defaultMessage: 'Find the broken mod' },
	searching: { id: 'plus.content.searching', defaultMessage: 'Finding the broken mod' },
	searchingText: {
		id: 'plus.content.searching-text',
		defaultMessage: 'Some mods are turned off for the search until it ends.',
	},
	continueSearch: { id: 'plus.content.continue-search', defaultMessage: 'Continue' },
	versionCheck: { id: 'plus.content.version-check', defaultMessage: 'Ready for a new version?' },
})

const {
	context,
	instance,
	installedItems,
	loading,
	highlightedItemId,
	isInstanceBusy,
	isContentLocked,
	isSharedMember,
	isServerInstance,
	isBlocking,
	policy,
	syncedContentModal,
	managedContentModal,
	managedState,
	upload,
	menu,
	refreshContentState,
	providerPack,
	updateHistoryModal,
	copyContentModal,
} = useInstanceContentManager()

provideContentManager(context)

const {
	managedDisableConfirmModal,
	pendingManagedDisableItems,
	managed,
	managedContentModalHeader,
	toggleManagedItem,
	toggleManagedItems,
	confirmManagedDisable,
} = managedState

const {
	unknownFileWarningModal,
	unknownFileName,
	offerSandbox,
	resolveUnknownFileWarning,
	handleUnknownFileContinue,
	handleUnknownFileSandbox,
} = upload

const { curseforgePack, technicInstaller, refresh: refreshPack } = providerPack

const exportModal = ref(null)
const compareModal = ref<InstanceType<typeof InstanceCompareModal> | null>(null)
const modCheckModal = ref<InstanceType<typeof ModCheckModal> | null>(null)
const performanceModal = ref<InstanceType<typeof PerformanceModsModal> | null>(null)
const hasModLoader = computed(() => instance.value?.loader !== 'vanilla')
const brokenModModal = ref<InstanceType<typeof BrokenModModal> | null>(null)
const versionCheckModal = ref<InstanceType<typeof VersionCheckModal> | null>(null)
const modSearch = ref<ModSearchStatus | null>(null)

async function loadSearch(): Promise<void> {
	modSearch.value = await plus_mod_search_current(instance.value.id).catch(() => null)
}

function onSearchChanged(): void {
	refreshContentState('must_revalidate')
	void loadSearch()
}

onMounted(loadSearch)
</script>
