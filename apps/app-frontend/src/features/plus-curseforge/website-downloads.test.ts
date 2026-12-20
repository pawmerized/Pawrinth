import { describe, expect, it, vi } from 'vitest'
import { nextTick, reactive } from 'vue'

import type { CfMissingFile } from '@/helpers/plus'

import {
	downloadPage,
	finishWebsiteDownloads,
	missingDownload,
	type WebsiteDownload,
	type WebsiteDownloadRow,
} from './website-downloads'

const missing = (reason: CfMissingFile['reason'], fileName: string | null): CfMissingFile => ({
	project_id: 448233,
	file_id: 7000001,
	name: 'Entity Culling',
	file_name: fileName,
	file_length: 123,
	download_page: 'https://www.curseforge.com/minecraft/mc-mods/entityculling/download/7000001',
	reason,
})

describe('downloads from CurseForge’s website', () => {
	it('counts a file that was still being added when the dialog closed', async () => {
		const item = (fileId: number) => ({ fileId }) as WebsiteDownload
		const rows = reactive<WebsiteDownloadRow[]>([
			{ item: item(1), status: 'adding', error: null },
			{ item: item(2), status: 'waiting', error: null },
		])
		const finish = vi.fn()
		const finished = finishWebsiteDownloads({ items: [], finish }, rows)
		await nextTick()
		expect(finish).not.toHaveBeenCalled()

		rows[0].status = 'added'
		await finished
		expect(finish).toHaveBeenCalledWith([item(2)])
	})

	it('links to the page that starts the download', () => {
		expect(downloadPage('https://www.curseforge.com/minecraft/mc-mods/entityculling/', 5)).toBe(
			'https://www.curseforge.com/minecraft/mc-mods/entityculling/download/5',
		)
		expect(downloadPage(null, 5)).toBeNull()
	})

	it('only offers a pack’s files that the website still has', () => {
		expect(missingDownload('pack', missing('not_distributable', 'ec.jar'))).toMatchObject({
			instanceId: 'pack',
			fileName: 'ec.jar',
			fileLength: 123,
		})
		expect(missingDownload('pack', missing('unavailable', 'ec.jar'))).toBeNull()
		expect(missingDownload('pack', missing('not_distributable', null))).toBeNull()
	})
})
