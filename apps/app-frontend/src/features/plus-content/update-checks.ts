import {
	defineMessages,
	injectNotificationManager,
	injectPopupNotificationManager,
	useFormatBytes,
	useVIntl,
} from '@modrinth/ui'
import { type Ref, ref, watch } from 'vue'

import { refreshPackUpdates } from '@/features/plus-updates/pack-updates'
import type UpdateHistoryModal from '@/features/plus-updates/update-history-modal.vue'
import { plus_operations_list, plus_update_preflight } from '@/helpers/plus'
import type { GameInstance } from '@/helpers/types'

const messages = defineMessages({
	summaryDone: { id: 'plus.content.summary.done', defaultMessage: 'Update finished' },
	summaryPartial: { id: 'plus.content.summary.partial', defaultMessage: 'Update partly finished' },
	summaryText: {
		id: 'plus.content.summary.text',
		defaultMessage:
			'{count, plural, one {# file changed} other {# files changed}}. Recovery data was saved, so you can go back.',
	},
	summaryRestore: {
		id: 'plus.content.summary.restore',
		defaultMessage: 'Restore previous versions',
	},
	noSpaceTitle: { id: 'plus.content.no-space', defaultMessage: 'Not enough disk space' },
	noSpaceText: {
		id: 'plus.content.no-space.text',
		defaultMessage:
			'Updating with recovery data needs about {required}, but {available} is free. Nothing was changed. Free up space, or turn off recovery data in settings to update without it.',
	},
	overBudgetTitle: {
		id: 'plus.content.over-budget',
		defaultMessage: 'Recovery data is over your allowance',
	},
	overBudgetText: {
		id: 'plus.content.over-budget.text',
		defaultMessage:
			'This update still saves recovery data. Remove old entries in Update history to free space.',
	},
})

/** What Pawrinth adds around Update all: a disk space check before, and a way back after. */
export function useUpdateChecks(
	instance: Ref<GameInstance>,
	isInstanceBusy: Readonly<Ref<boolean>>,
) {
	const { formatMessage } = useVIntl()
	const formatBytes = useFormatBytes()
	const { addNotification, handleError } = injectNotificationManager()
	const { addPopupNotification } = injectPopupNotificationManager()
	const updateHistoryModal = ref<InstanceType<typeof UpdateHistoryModal> | null>(null)
	let summaryFrom: number | null = null

	/** Whether there is room for the update. Says so when there isn't. */
	async function hasRoomToUpdate(): Promise<boolean> {
		const preflight = await plus_update_preflight(instance.value.id)
		if (preflight.rollback_enabled && !preflight.enough_space) {
			addNotification({
				type: 'error',
				title: formatMessage(messages.noSpaceTitle),
				text: formatMessage(messages.noSpaceText, {
					required: formatBytes(preflight.required_bytes, 1),
					available: formatBytes(preflight.available_bytes, 1),
				}),
			})
			return false
		}
		if (preflight.over_budget) {
			addNotification({
				type: 'warning',
				title: formatMessage(messages.overBudgetTitle),
				text: formatMessage(messages.overBudgetText),
			})
		}
		return true
	}

	/** Shows what changed once the update that was just started is done. */
	function summarizeWhenDone() {
		summaryFrom = Date.now() / 1000 - 5
	}

	async function showSummary(startedAt: number) {
		const [latest] = await plus_operations_list(instance.value.id)
		if (!latest || latest.kind !== 'update_all' || latest.created_at < startedAt) return
		addPopupNotification({
			contentType: 'standard',
			type: latest.state === 'applied' ? 'success' : 'warning',
			title: formatMessage(
				latest.state === 'applied' ? messages.summaryDone : messages.summaryPartial,
			),
			text: formatMessage(messages.summaryText, { count: latest.items.length }),
			buttons: [
				{
					label: formatMessage(messages.summaryRestore),
					action: () => updateHistoryModal.value?.show(),
					color: 'standard',
				},
			],
		})
	}

	watch(isInstanceBusy, (busy) => {
		if (!busy) void refreshPackUpdates(true)
		if (busy || summaryFrom === null) return
		const startedAt = summaryFrom
		summaryFrom = null
		showSummary(startedAt).catch(handleError)
	})

	return { updateHistoryModal, hasRoomToUpdate, summarizeWhenDone }
}
