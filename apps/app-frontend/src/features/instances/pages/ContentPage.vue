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
			</template>
			<template #notices>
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
import { ArrowLeftRightIcon, HistoryIcon, ScanEyeIcon } from '@modrinth/assets'
import {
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
import { ref } from 'vue'

import ExportModal from '@/components/ui/ExportModal.vue'
import SyncedContentModal from '@/components/ui/instance/SyncedContentModal.vue'
import { useInstanceContentManager } from '@/features/instances/content/use-instance-content-manager'
import MissingFilesNotice from '@/features/plus-content/missing-files-notice.vue'
import CopyContentModal from '@/features/plus-copy/copy-content-modal.vue'
import ModCheckModal from '@/features/plus-mods/mod-check-modal.vue'
import TechnicInstall from '@/features/plus-technic/technic-install.vue'
import InstanceCompareModal from '@/features/plus-updates/instance-compare-modal.vue'
import UpdateHistoryModal from '@/features/plus-updates/update-history-modal.vue'

const { formatMessage } = useVIntl()
const messages = defineMessages({
	updateHistory: { id: 'plus.content.update-history', defaultMessage: 'Update history' },
	compare: { id: 'plus.content.compare', defaultMessage: 'Compare' },
	checkMods: {
		id: 'plus.content.check-mods',
		defaultMessage: 'Check mods: recognise, find duplicates',
	},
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
</script>
