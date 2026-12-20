import { describe, expect, it, vi } from 'vitest'
import { nextTick, reactive } from 'vue'

import {
	type CfInstallPlan,
	type CfMissingFile,
	plus_cf_install,
	plus_cf_plan_install,
} from '@/helpers/plus'

import {
	addMissingFiles,
	closeWebsiteDownloads,
	downloadPage,
	finishWebsiteDownloads,
	missingDownload,
	type WebsiteDownload,
	websiteDownloadRequest,
	type WebsiteDownloadRow,
} from './website-downloads'

vi.mock('@/helpers/plus', () => ({
	plus_cf_apply_updates: vi.fn(),
	plus_cf_install: vi.fn(),
	plus_cf_plan_install: vi.fn(),
}))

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

	it('only asks for the missing files that can’t be downloaded', async () => {
		vi.mocked(plus_cf_plan_install).mockImplementation(async (_instance, _project, fileId) => {
			if (fileId === 3) throw new Error('offline')
			return { can_download: fileId === 1 } as CfInstallPlan
		})
		const files = [1, 2, 3].map(
			(fileId) => ({ instanceId: 'pack', projectId: 9, fileId }) as WebsiteDownload,
		)
		const added = addMissingFiles(files)
		await vi.waitFor(() => expect(websiteDownloadRequest.value).not.toBeNull())
		expect(plus_cf_install).toHaveBeenCalledOnce()
		expect(plus_cf_install).toHaveBeenCalledWith('pack', 9, 1, true, true, null)
		expect(websiteDownloadRequest.value?.items).toEqual([files[1], files[2]])
		websiteDownloadRequest.value?.finish([])
		closeWebsiteDownloads()
		await added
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
