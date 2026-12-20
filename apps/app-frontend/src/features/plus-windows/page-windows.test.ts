import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'

import {
	forgetMiddleClick,
	handleMiddleClick,
	isResourcePage,
	keepSparePageWindow,
	openMiddleClickedPagesInWindows,
} from './page-windows'

const opened = vi.hoisted(() => [] as { label: string; url: string }[])
const events = vi.hoisted(() => ({
	handlers: new Map<string, (event: { payload: string }) => void>(),
	sent: [] as { target: string; event: string; payload: string }[],
}))

vi.mock('@tauri-apps/api/event', () => ({
	listen: async (event: string, handler: (event: { payload: string }) => void) => {
		events.handlers.set(event, handler)
		return () => {}
	},
	emit: async () => {},
	emitTo: async (target: string, event: string, payload: string) => {
		events.sent.push({ target, event, payload })
	},
}))

vi.mock('@tauri-apps/api/window', () => ({
	getCurrentWindow: () => ({
		label: 'main',
		innerSize: async () => ({ toLogical: () => ({ width: 1280, height: 800 }) }),
		scaleFactor: async () => 1,
	}),
}))

vi.mock('@tauri-apps/api/webviewWindow', () => ({
	getAllWebviewWindows: async () => [{ label: 'main' }, { label: 'page-1' }],
	WebviewWindow: class {
		label: string
		constructor(label: string, options: { url: string }) {
			this.label = label
			opened.push({ label, url: options.url })
		}

		async once(event: string, handler: () => void) {
			if (event === 'tauri://created') handler()
		}
	},
}))

vi.stubGlobal('MouseEvent', class extends Event {})

function middleClick() {
	handleMiddleClick({
		button: 1,
		preventDefault: () => {},
		target: { dispatchEvent: () => true },
	} as unknown as MouseEvent)
}

async function setup() {
	const page = { template: '<div />' }
	const router = createRouter({
		history: createMemoryHistory(),
		routes: [
			{ path: '/', component: page },
			{ path: '/browse/:projectType', component: page },
			{ path: '/project/:id', component: page },
			{ path: '/curseforge/project/:id', component: page },
		],
	})
	openMiddleClickedPagesInWindows(router, (error) => {
		throw error
	})
	await router.push('/browse/mod')
	return router
}

describe('middle-clicking a resource', () => {
	beforeEach(() => {
		opened.length = 0
		forgetMiddleClick()
	})

	it('opens its page in a new window and leaves this one where it was', async () => {
		const router = await setup()
		middleClick()
		await router.push('/curseforge/project/238222?i=survival')
		await vi.waitFor(() => expect(opened).toHaveLength(1))
		expect(opened[0]).toEqual({ label: 'page-2', url: '/curseforge/project/238222?i=survival' })
		expect(router.currentRoute.value.fullPath).toBe('/browse/mod')
	})

	it('leaves normal clicks, other pages and cancelled middle clicks alone', async () => {
		const router = await setup()
		await router.push('/project/sodium')
		expect(router.currentRoute.value.fullPath).toBe('/project/sodium')

		middleClick()
		await router.push('/browse/shader')
		await router.push('/project/iris')
		expect(router.currentRoute.value.fullPath).toBe('/project/iris')

		middleClick()
		forgetMiddleClick()
		await router.push('/curseforge/project/1')
		expect(router.currentRoute.value.fullPath).toBe('/curseforge/project/1')
		expect(opened).toHaveLength(0)
	})

	it('shows a page in the spare window when one is ready, then boots the next spare', async () => {
		vi.useFakeTimers()
		const router = await setup()
		keepSparePageWindow((error) => {
			throw error
		})
		await vi.advanceTimersByTimeAsync(10000)
		expect(opened).toEqual([{ label: 'page-2', url: '/pop-out' }])
		events.handlers.get('plus://page-window-ready')?.({ payload: 'page-2' })

		middleClick()
		await router.push('/project/sodium')
		await vi.waitFor(() => expect(events.sent).toHaveLength(1))
		expect(events.sent[0]).toEqual({
			target: 'page-2',
			event: 'plus://page-window-show',
			payload: '/project/sodium',
		})
		expect(opened).toHaveLength(1)

		await vi.advanceTimersByTimeAsync(3000)
		expect(opened).toHaveLength(2)
		expect(opened[1].url).toBe('/pop-out')
		vi.useRealTimers()
	})

	it('takes back the spare that was waiting before the main window reloaded', async () => {
		vi.resetModules()
		vi.useFakeTimers()
		const reloaded = await import('./page-windows')
		reloaded.keepSparePageWindow(() => {})
		events.handlers.get('plus://page-window-ready')?.({ payload: 'page-1' })
		await vi.advanceTimersByTimeAsync(10000)
		expect(opened).toHaveLength(0)
		vi.useRealTimers()
	})

	it('knows which pages are resources', () => {
		expect(isResourcePage('/project/abc/versions')).toBe(true)
		expect(isResourcePage('/curseforge/project/1/gallery')).toBe(true)
		expect(isResourcePage('/technic/pack/tekkit')).toBe(true)
		expect(isResourcePage('/curseforge/mc-mods')).toBe(false)
		expect(isResourcePage('/instance/local%3Aabc')).toBe(false)
	})
})
