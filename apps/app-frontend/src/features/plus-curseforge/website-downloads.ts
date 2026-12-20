import { until } from '@vueuse/core'
import { shallowRef } from 'vue'

import {
	type CfFile,
	type CfMissingFile,
	plus_cf_apply_updates,
	plus_cf_install,
	plus_cf_plan_install,
} from '@/helpers/plus'

/** A file someone downloads from CurseForge's website for Pawrinth to add to an instance. */
export interface WebsiteDownload {
	instanceId: string
	projectId: number
	fileId: number
	name: string
	fileName: string
	/** 0 when it isn't known. */
	fileLength: number
	/** CurseForge's page that starts the download, when CurseForge gives the project's site. */
	page: string | null
	/** An installed file of the project that this one replaces, as a recorded update. */
	replacePath?: string
}

export type WebsiteDownloadRequest = {
	items: WebsiteDownload[]
	finish: (notAdded: WebsiteDownload[]) => void
}

export type WebsiteDownloadRow = {
	item: WebsiteDownload
	status: 'waiting' | 'adding' | 'added' | 'failed'
	error: string | null
}

/** The open request, which `website-download-modal.vue` shows in its window. */
export const websiteDownloadRequest = shallowRef<WebsiteDownloadRequest | null>(null)

/**
 * Asks for files to be downloaded from CurseForge's website. Resolves with the ones
 * that weren't added once the dialog closes, which it does by itself when every one
 * is in its instance. A new request closes one still open.
 */
export function requestWebsiteDownloads(items: WebsiteDownload[]): Promise<WebsiteDownload[]> {
	return new Promise((finish) => {
		websiteDownloadRequest.value = { items, finish }
	})
}

/** Closes the dialog. Whatever was already added stays added. */
export function closeWebsiteDownloads(): void {
	websiteDownloadRequest.value = null
}

/** A file already being added still lands in its instance, so the answer waits for it. */
export async function finishWebsiteDownloads(
	request: WebsiteDownloadRequest,
	rows: WebsiteDownloadRow[],
): Promise<void> {
	await until(() => rows.some((row) => row.status === 'adding')).toBe(false)
	request.finish(rows.filter((row) => row.status !== 'added').map((row) => row.item))
}

export function downloadPage(websiteUrl: string | null, fileId: number): string | null {
	return websiteUrl ? `${websiteUrl.replace(/\/+$/, '')}/download/${fileId}` : null
}

export function fileDownload(
	instanceId: string,
	project: { id: number; name: string; websiteUrl: string | null },
	file: CfFile,
): WebsiteDownload {
	return {
		instanceId,
		projectId: project.id,
		fileId: file.id,
		name: project.name,
		fileName: file.fileName,
		fileLength: file.fileLength,
		page: downloadPage(project.websiteUrl, file.id),
	}
}

/**
 * Switches an installed CurseForge file to another version, through CurseForge's website
 * when only it offers that version. Resolves `false` if that download is left unfinished.
 */
export async function switchCurseforgeFile(
	instanceId: string,
	relativePath: string,
	projectId: number,
	fileId: number,
): Promise<boolean> {
	const plan = await plus_cf_plan_install(instanceId, projectId, fileId, null)
	if (!plan.website_only) {
		await plus_cf_apply_updates(instanceId, [
			{ relative_path: relativePath, project_id: projectId, file_id: fileId },
		])
		return true
	}
	const project = {
		id: projectId,
		name: plan.project.name,
		websiteUrl: plan.project.links.websiteUrl,
	}
	const download = { ...fileDownload(instanceId, project, plan.file), replacePath: relativePath }
	return (await requestWebsiteDownloads([download])).length === 0
}

/**
 * Adds a modpack's missing files. The ones their authors also publish on Modrinth or GitHub
 * are downloaded right away, and only the rest need CurseForge's website.
 */
export async function addMissingFiles(files: WebsiteDownload[]): Promise<void> {
	const onWebsite: WebsiteDownload[] = []
	for (const file of files) {
		const { instanceId, projectId, fileId } = file
		try {
			const plan = await plus_cf_plan_install(instanceId, projectId, fileId, null)
			if (plan.can_download) await plus_cf_install(instanceId, projectId, fileId, true, true, null)
			else onWebsite.push(file)
		} catch {
			onWebsite.push(file)
		}
	}
	if (onWebsite.length > 0) await requestWebsiteDownloads(onWebsite)
}

/** A modpack's file that only CurseForge's website offers, ready to fetch into its instance. */
export function missingDownload(instanceId: string, file: CfMissingFile): WebsiteDownload | null {
	if (file.reason !== 'not_distributable' || !file.file_name) return null
	return {
		instanceId,
		projectId: file.project_id,
		fileId: file.file_id,
		name: file.name,
		fileName: file.file_name,
		fileLength: file.file_length,
		page: file.download_page,
	}
}
