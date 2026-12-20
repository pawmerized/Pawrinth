import { beforeEach, describe, expect, it, vi } from 'vitest'

import {
	hasOpenHolds,
	holdModLibrary,
	useModLibraryAutoInstall,
	whenHoldsReleased,
} from './auto-install'

type HoldMessage = { instanceId: string; held: boolean }

const mocks = vi.hoisted(() => ({
	install: vi.fn(async (_instanceId: string) => ({ installed: [], skipped: [] })),
	onJob: null as null | ((job: unknown) => Promise<void>),
	onHold: null as null | ((event: { payload: HoldMessage }) => void),
	sent: [] as { target: string; payload: HoldMessage }[],
	pageWindow: false,
}))

vi.mock('@modrinth/ui', () => ({
	defineMessages: (messages: unknown) => messages,
	useVIntl: () => ({ formatMessage: () => '' }),
}))
vi.mock('@/helpers/plus', () => ({
	plus_mod_library_install: (instanceId: string) => mocks.install(instanceId),
}))
vi.mock('@/composables/use-app-event', () => ({
	useAppEvent: (_type: string, handler: (job: unknown) => Promise<void>) => {
		mocks.onJob = handler
	},
}))
vi.mock('@tauri-apps/api/event', () => ({
	listen: async (_event: string, handler: (event: { payload: HoldMessage }) => void) => {
		mocks.onHold = handler
		return () => {}
	},
	emitTo: async (target: string, _event: string, payload: HoldMessage) => {
		mocks.sent.push({ target, payload })
	},
}))
vi.mock('@/features/plus-windows/page-windows', () => ({
	get isPageWindow() {
		return mocks.pageWindow
	},
}))
vi.mock('vue', () => ({ onScopeDispose: () => {} }))

const created = (instanceId: string, jobId: string) => ({
	kind: 'create_instance',
	status: 'succeeded',
	instance_id: instanceId,
	job_id: jobId,
	target: {},
})

describe('the mod library in new instances', () => {
	beforeEach(() => {
		mocks.install.mockClear()
		mocks.sent.length = 0
		mocks.pageWindow = false
	})

	it('waits while an instance is held, then installs once', async () => {
		useModLibraryAutoInstall({} as never, () => ({}) as never)
		const release = holdModLibrary('from-a-mod-page')

		await mocks.onJob?.(created('from-a-mod-page', 'job-1'))
		expect(mocks.install).not.toHaveBeenCalled()

		release()
		expect(mocks.install).toHaveBeenCalledWith('from-a-mod-page')

		release()
		await mocks.onJob?.(created('from-create-instance', 'job-2'))
		expect(mocks.install).toHaveBeenCalledWith('from-create-instance')
		expect(mocks.install).toHaveBeenCalledTimes(2)
	})

	it('sends a pop-out window’s hold to the main window instead of keeping it', () => {
		mocks.pageWindow = true
		const release = holdModLibrary('from-a-pop-out')
		release()
		expect(mocks.sent).toEqual([
			{ target: 'main', payload: { instanceId: 'from-a-pop-out', held: true } },
			{ target: 'main', payload: { instanceId: 'from-a-pop-out', held: false } },
		])
	})

	it('lets a closing pop-out wait until its installs are done', async () => {
		mocks.pageWindow = true
		expect(hasOpenHolds()).toBe(false)
		await whenHoldsReleased()

		const first = holdModLibrary('first')
		const second = holdModLibrary('second')
		let released = false
		const waiting = whenHoldsReleased().then(() => {
			released = true
		})

		first()
		await Promise.resolve()
		expect(released).toBe(false)
		expect(hasOpenHolds()).toBe(true)

		second()
		await waiting
		expect(released).toBe(true)
		expect(hasOpenHolds()).toBe(false)

		second()
		expect(mocks.sent.filter((message) => !message.payload.held)).toHaveLength(2)
	})

	it('keeps the main window waiting for a hold sent from a pop-out', async () => {
		useModLibraryAutoInstall({} as never, () => ({}) as never)
		mocks.onHold?.({ payload: { instanceId: 'held-elsewhere', held: true } })

		await mocks.onJob?.(created('held-elsewhere', 'job-3'))
		expect(mocks.install).not.toHaveBeenCalled()

		mocks.onHold?.({ payload: { instanceId: 'held-elsewhere', held: false } })
		expect(mocks.install).toHaveBeenCalledWith('held-elsewhere')
		expect(mocks.install).toHaveBeenCalledTimes(1)
	})
})
