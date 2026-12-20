import { invoke } from '@tauri-apps/api/core'
import { emit, emitTo, listen } from '@tauri-apps/api/event'
import {
	getAllWebviewWindows,
	getCurrentWebviewWindow,
	WebviewWindow,
} from '@tauri-apps/api/webviewWindow'
import { getCurrentWindow } from '@tauri-apps/api/window'
import type { Router } from 'vue-router'

const PAGE_WINDOW_PREFIX = 'page-'
/** Project pages from Modrinth, CurseForge and Technic. */
const RESOURCE_PAGES = ['/project/', '/curseforge/project/', '/technic/pack/']
/** How long a middle click can take to turn into a page, for pages that load something first. */
const MIDDLE_CLICK_LIFETIME_MS = 3000
/** Smaller than the main window, which also has the navigation rail. */
const MIN_WIDTH = 1000
const DEFAULT_MAX_WIDTH = 1200
const MIN_HEIGHT = 700
/** The empty route a spare pop-out waits on (`routes.js`). */
const SPARE_PATH = '/pop-out'
/** Startup and the page someone just opened come first, so a spare boots this much later. */
const FIRST_SPARE_DELAY_MS = 10000
const NEXT_SPARE_DELAY_MS = 3000
/** Main window to a spare: show this page. */
const SHOW_EVENT = 'plus://page-window-show'
/** Spare to the main window: booted and waiting. */
const READY_EVENT = 'plus://page-window-ready'
/** Main window to every spare: say you're ready again, since a reload forgot about you. */
const FIND_EVENT = 'plus://page-window-find'
/** Pop-out to the main window: open this page, so pop-outs use its spare too. */
const OPEN_EVENT = 'plus://page-window-open'

/**
 * Slim pop-out windows opened by middle-clicking a resource. They show just the page, with
 * no navigation rail, library or home panels, and leave work for the whole app, such as
 * update checks, deep links and the mod library, to the main window.
 */
export const isPageWindow = getCurrentWindow().label.startsWith(PAGE_WINDOW_PREFIX)

let middleClickAt: number | null = null
/** The main window keeps one pop-out booted and hidden, so a middle click only has to show it. */
let keepingSpare = false
let spare: { label: string; ready: boolean } | null = null
let spareTimer: ReturnType<typeof setTimeout> | null = null
let creating: Promise<unknown> = Promise.resolve()

export function isResourcePage(path: string): boolean {
	return RESOURCE_PAGES.some((prefix) => path.startsWith(prefix))
}

/** Does a normal click instead, and remembers that the page it opens belongs in a new window. */
export function handleMiddleClick(event: MouseEvent): void {
	if (event.button !== 1) return
	event.preventDefault()
	middleClickAt = Date.now()
	event.target?.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }))
}

/** Any later press ends the middle click, so a click somewhere else never opens a window. */
export function forgetMiddleClick(): void {
	middleClickAt = null
}

/**
 * A resource page that a middle click opens goes to a new window, and this one stays put.
 * Only the first navigation after the click counts.
 */
export function openMiddleClickedPagesInWindows(router: Router, onError: (error: unknown) => void) {
	router.beforeEach((to) => {
		const clicked = middleClickAt !== null && Date.now() - middleClickAt < MIDDLE_CLICK_LIFETIME_MS
		middleClickAt = null
		if (!clicked || !isResourcePage(to.path)) return true
		const opening = isPageWindow
			? emitTo('main', OPEN_EVENT, to.fullPath)
			: openPageWindow(to.fullPath, onError)
		opening.catch(onError)
		return false
	})
}

/** For the main window: keeps a spare pop-out ready, and opens the pages pop-outs ask for. */
export function keepSparePageWindow(onError: (error: unknown) => void): void {
	keepingSpare = true
	void listen<string>(READY_EVENT, ({ payload }) => {
		spare ??= { label: payload, ready: true }
		if (spare.label === payload) spare.ready = true
	}).then(() => emit(FIND_EVENT))
	void listen<string>(OPEN_EVENT, ({ payload }) => {
		openPageWindow(payload, onError).catch(onError)
	})
	scheduleSpare(FIRST_SPARE_DELAY_MS, onError)
}

/** Whether this pop-out was booted as a spare, to wait hidden until it's given a page. */
export function startedAsSpare(): boolean {
	return isPageWindow && window.location.pathname === SPARE_PATH
}

/**
 * For a spare: loads the code of the pages it can be given, tells the main window it's
 * ready, then shows the first page it's given straight away, while that page loads.
 */
export async function waitAsSpare(router: Router): Promise<void> {
	for (const route of router.getRoutes()) {
		if (!isResourcePage(route.path)) continue
		for (const component of Object.values(route.components ?? {})) {
			if (typeof component === 'function') {
				Promise.resolve()
					.then(component as () => unknown)
					.catch(() => {})
			}
		}
	}
	const label = getCurrentWindow().label
	const stopAnswering = await listen(FIND_EVENT, () => emitTo('main', READY_EVENT, label))
	const stop = await getCurrentWebviewWindow().listen<string>(SHOW_EVENT, async ({ payload }) => {
		stop()
		stopAnswering()
		const navigating = router.replace(payload)
		await invoke('show_window')
		await navigating
	})
	await emitTo('main', READY_EVENT, label)
}

async function openPageWindow(path: string, onError: (error: unknown) => void): Promise<void> {
	const ready = spare?.ready ? spare.label : null
	if (ready) {
		spare = null
		await emitTo(ready, SHOW_EVENT, path)
	} else {
		await createPageWindow(path)
	}
	scheduleSpare(NEXT_SPARE_DELAY_MS, onError)
}

function scheduleSpare(delay: number, onError: (error: unknown) => void): void {
	if (!keepingSpare || spareTimer) return
	spareTimer = setTimeout(() => {
		spareTimer = null
		if (!spare) bootSpare().catch(onError)
	}, delay)
}

async function bootSpare(): Promise<void> {
	const page = await createPageWindow(SPARE_PATH)
	spare ??= { label: page.label, ready: false }
	void page.once('tauri://destroyed', () => {
		if (spare?.label === page.label) spare = null
	})
}

/** Labels are reused once their window closes, so saved window positions don't pile up. */
function freeLabel(taken: string[]): string {
	let number = 1
	while (taken.includes(`${PAGE_WINDOW_PREFIX}${number}`)) number++
	return `${PAGE_WINDOW_PREFIX}${number}`
}

/** One at a time, so two windows never pick the same free label. */
function createPageWindow(path: string): Promise<WebviewWindow> {
	const created = creating.then(() => newPageWindow(path))
	creating = created.catch(() => {})
	return created
}

async function newPageWindow(path: string): Promise<WebviewWindow> {
	const current = getCurrentWindow()
	const [size, scale, windows] = await Promise.all([
		current.innerSize(),
		current.scaleFactor(),
		getAllWebviewWindows(),
	])
	const { width, height } = size.toLogical(scale)
	const page = new WebviewWindow(freeLabel(windows.map((window) => window.label)), {
		url: path,
		title: 'Pawrinth',
		width: Math.min(Math.max(width, MIN_WIDTH), DEFAULT_MAX_WIDTH),
		height: Math.max(height, MIN_HEIGHT),
		minWidth: MIN_WIDTH,
		minHeight: MIN_HEIGHT,
		center: true,
		decorations: false,
		shadow: true,
		// It shows itself once the app is ready, so the splash screen is never seen.
		visible: false,
	})
	await new Promise<void>((resolve, reject) => {
		void page.once('tauri://created', () => resolve())
		void page.once('tauri://error', (event) => reject(event.payload))
	})
	return page
}
