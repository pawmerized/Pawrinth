import { ref, shallowRef, watch } from 'vue'

import { handleSevereError } from '@/composables/use-error.js'
import { injectInstancePage } from '@/features/instances/instance-context'
import { getWorldIdentifier } from '@/features/worlds/world-utils'
import { startJoinServer, startJoinSingleplayerWorld } from '@/platform/app-lib/worlds/commands'
import type { ServerWorld, World } from '@/platform/app-lib/worlds/types'
import { injectServerInstall } from '@/providers/server-install'

function isSameWorld(world: World, other: World | undefined) {
	if (world.type === 'server' && other?.type === 'server') return world.address === other.address
	if (world.type === 'singleplayer' && other?.type === 'singleplayer') {
		return world.path === other.path
	}
	return false
}

export function useWorldLaunch(isManagedServerWorld: (world: World) => world is ServerWorld) {
	const instancePage = injectInstancePage()
	const { playServerProject } = injectServerInstall()

	const startingInstance = ref(false)
	const worldPlaying = shallowRef<World>()

	/** Resolves null when the game wasn't started because mods are missing. */
	async function launch(world: World): Promise<unknown> {
		const instance = instancePage.instance.value
		if (world.type === 'singleplayer') {
			return await startJoinSingleplayerWorld(instance.id, world.path)
		}

		const managedProjectId = instance.link?.project_id
		if (managedProjectId && isManagedServerWorld(world)) {
			await playServerProject(managedProjectId)
			return true
		}
		return await startJoinServer(instance.id, world.address)
	}

	async function joinWorld(world: World) {
		if (instancePage.instance.value.launch_blocked) return
		console.info(`Joining world ${getWorldIdentifier(world)}`)
		startingInstance.value = true
		worldPlaying.value = world
		try {
			if ((await launch(world)) === null) worldPlaying.value = undefined
			await instancePage.refreshPlayState()
		} catch (error) {
			handleSevereError(error, { instanceId: instancePage.instance.value.id })
			worldPlaying.value = undefined
		} finally {
			startingInstance.value = false
		}
	}

	function stop() {
		return instancePage.stop()
	}

	function isPlayingWorld(world: World) {
		return isSameWorld(world, worldPlaying.value)
	}

	watch(instancePage.playing, (playing) => {
		if (!playing) worldPlaying.value = undefined
	})

	return {
		startingInstance,
		joinWorld,
		stop,
		isPlayingWorld,
	}
}
