import { ServerIcon, TerminalSquareIcon } from '@modrinth/assets'
import {
	type ButtonMenuLeafOption,
	defineMessages,
	injectNotificationManager,
	useVIntl,
} from '@modrinth/ui'
import { open as chooseFolder } from '@tauri-apps/plugin-dialog'
import { ref } from 'vue'

import { toError } from '@/helpers/errors'
import { plus_server_pack_create } from '@/helpers/plus'
import type { GameInstance } from '@/helpers/types'
import { openPath } from '@/helpers/utils.js'

import { serverConsoleFor } from './server-console'

const messages = defineMessages({
	action: { id: 'plus.server-pack.action', defaultMessage: 'Make a server pack' },
	console: { id: 'plus.server-pack.console', defaultMessage: 'Server console' },
	choose: {
		id: 'plus.server-pack.choose',
		defaultMessage: 'Choose where to put the server folder',
	},
	making: {
		id: 'plus.server-pack.making',
		defaultMessage: 'Making a server pack for {name}…',
	},
	ready: { id: 'plus.server-pack.ready', defaultMessage: 'Server pack ready' },
	summary: {
		id: 'plus.server-pack.summary',
		defaultMessage:
			'{mods, plural, one {# mod} other {# mods}} included.{left, plural, =0 {} other { Left out because they only work in the game client: {names}.}} Read README.txt in the folder before starting it.',
	},
})

const making = ref(false)

/** The menu entry that builds a server folder from an instance. */
export function useServerPack() {
	const { formatMessage } = useVIntl()
	const { addNotification, handleError } = injectNotificationManager()

	/** Builds the folder where the user chooses, then opens it. */
	async function makeServerPack(instance: GameInstance) {
		if (making.value) return
		const parent = await chooseFolder({
			directory: true,
			multiple: false,
			title: formatMessage(messages.choose),
		})
		if (typeof parent !== 'string') return
		making.value = true
		addNotification({
			type: 'info',
			title: formatMessage(messages.making, { name: instance.name }),
		})
		try {
			const report = await plus_server_pack_create(instance.id, parent)
			addNotification({
				type: report.left_out.length > 0 ? 'warning' : 'success',
				title: formatMessage(messages.ready),
				text: formatMessage(messages.summary, {
					mods: report.mods,
					left: report.left_out.length,
					names: report.left_out.map((item) => item.file).join(', '),
				}),
			})
			await openPath(report.folder)
		} catch (error) {
			handleError(toError(error))
		} finally {
			making.value = false
		}
	}

	const getServerPackOption = (instance: GameInstance): ButtonMenuLeafOption => ({
		id: 'server-pack',
		label: formatMessage(messages.action),
		icon: ServerIcon,
		action: () => void makeServerPack(instance),
	})

	const getServerConsoleOption = (instance: GameInstance): ButtonMenuLeafOption => ({
		id: 'server-console',
		label: formatMessage(messages.console),
		icon: TerminalSquareIcon,
		action: () => {
			serverConsoleFor.value = { id: instance.id, name: instance.name }
		},
	})

	return { getServerPackOption, getServerConsoleOption }
}
