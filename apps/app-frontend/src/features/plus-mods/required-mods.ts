import { shallowRef } from 'vue'

import { type MissingRequirement, plus_mods_missing } from '@/helpers/plus'

export type RequiredModsRequest = {
	instanceId: string
	missing: MissingRequirement[]
	/** `true` starts the game. */
	finish: (play: boolean) => void
}

/** The open question, which `required-mods-modal.vue` shows. */
export const requiredModsRequest = shallowRef<RequiredModsRequest | null>(null)

/**
 * Checks that every mod the instance's turned-on mods need is there before the game
 * starts, and asks what to do when one isn't. Resolves `true` to start the game. A check
 * that fails never stops anyone playing.
 */
export async function confirmRequiredMods(instanceId: string): Promise<boolean> {
	let missing: MissingRequirement[]
	try {
		missing = await plus_mods_missing(instanceId)
	} catch (error) {
		console.warn("Couldn't check the instance's required mods", error)
		return true
	}
	if (missing.length === 0) return true
	requiredModsRequest.value?.finish(false)
	return new Promise((finish) => {
		requiredModsRequest.value = { instanceId, missing, finish }
	})
}
