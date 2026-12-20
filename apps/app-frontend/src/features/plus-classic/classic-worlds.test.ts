import { describe, expect, it, vi } from 'vitest'
import { effectScope, nextTick, ref } from 'vue'

import { useQuickplayFilters } from '@/features/instances/pages/quickplay-page/composables/use-quickplay-filters'
import type { ServerWorld, SingleplayerWorld, World } from '@/platform/app-lib/worlds/types'

vi.mock('@modrinth/ui', () => ({
	commonMessages: { singleplayerLabel: { defaultMessage: 'Singleplayer' } },
	defineMessages: (messages: unknown) => messages,
	useVIntl: () => ({
		formatMessage: (message: { defaultMessage: string }) => message.defaultMessage,
	}),
}))

const world = { type: 'singleplayer', name: 'Home', path: 'home' } as SingleplayerWorld
const vanilla = { type: 'server', name: 'Plain', address: 'a', index: 0 } as ServerWorld
const modded = {
	type: 'server',
	name: 'Packed',
	address: 'b',
	index: 1,
	content_kind: 'modpack',
} as ServerWorld

function setup(together: boolean) {
	const singleList = ref<World[] | null>(together ? [vanilla, world, modded] : null)
	const view = effectScope().run(() =>
		useQuickplayFilters({
			serverWorlds: ref([vanilla, modded]),
			singleplayerWorlds: ref([world]),
			singleList,
			getServerAvailability: () => 'online',
			highlightedWorld: undefined,
			loaded: true,
		}),
	)!
	const names = () => view.filteredWorlds.value.map(({ name }) => name)
	return { ...view, singleList, names }
}

describe('servers and worlds in one list', () => {
	it('shows everything in the order it came in', () => {
		const { names, filterOptions } = setup(true)
		expect(names()).toEqual(['Plain', 'Home', 'Packed'])
		expect(filterOptions.value.map(({ id }) => id)).toEqual(['singleplayer', 'vanilla', 'modded'])
	})

	it('filters worlds and servers apart and together', () => {
		const { names, selectedFilters } = setup(true)
		selectedFilters.value = ['singleplayer']
		expect(names()).toEqual(['Home'])
		selectedFilters.value = ['modded']
		expect(names()).toEqual(['Packed'])
		selectedFilters.value = ['singleplayer', 'modded']
		expect(names()).toEqual(['Home', 'Packed'])
	})

	it('drops the singleplayer filter when the tabs come back', async () => {
		const { names, selectedFilters, singleList } = setup(true)
		selectedFilters.value = ['singleplayer']
		singleList.value = null
		await nextTick()
		expect(selectedFilters.value).toEqual([])
		expect(names()).toEqual(['Plain', 'Packed'])
	})
})
