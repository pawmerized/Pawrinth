import { emit, listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'

const CHANGED_EVENT = 'plus://changed-elsewhere'

/** What windows keep their own copy of. */
export type SharedState = 'app-settings' | 'plus-settings' | 'accounts'
type Change = { what: SharedState; from: string }

/** Tells the other windows, the waiting spare pop-out included, to read it again. */
export async function announceChange(what: SharedState): Promise<void> {
	try {
		await emit(CHANGED_EVENT, { what, from: getCurrentWindow().label } satisfies Change)
	} catch (error) {
		console.error(`Failed to tell other windows about changed ${what}`, error)
	}
}

export function onChangeElsewhere(what: SharedState, reload: () => Promise<unknown>): void {
	listen<Change>(CHANGED_EVENT, ({ payload }) => {
		if (payload.what !== what || payload.from === getCurrentWindow().label) return
		reload().catch((error) => console.error(`Failed to reload changed ${what}`, error))
	}).catch((error) => console.error(`Failed to follow changes to ${what}`, error))
}
