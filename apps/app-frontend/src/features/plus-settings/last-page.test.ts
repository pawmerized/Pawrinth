import { describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'

import { restoreLastPage } from './last-page'

vi.mock('./use-plus-settings', () => ({
	usePlusSettings: () => ({ settings: { value: { interface: { remember_last_page: false } } } }),
}))

const stored = new Map<string, string>()
vi.stubGlobal('window', {
	localStorage: {
		getItem: (key: string) => stored.get(key) ?? null,
		setItem: (key: string, value: string) => stored.set(key, value),
	},
})

describe('the remembered last page', () => {
	it('keeps pages that were shown and ignores navigations that were cancelled', async () => {
		const page = { template: '<div />' }
		const router = createRouter({
			history: createMemoryHistory(),
			routes: [
				{ path: '/browse/mod', component: page },
				{ path: '/project/:id', component: page },
			],
		})
		router.beforeEach((to) => to.path !== '/project/cancelled')
		restoreLastPage(router)

		await router.push('/browse/mod')
		await router.push('/project/cancelled')
		expect(stored.get('plus-last-page')).toBe('/browse/mod')

		await router.push('/project/sodium')
		expect(stored.get('plus-last-page')).toBe('/project/sodium')
	})
})
