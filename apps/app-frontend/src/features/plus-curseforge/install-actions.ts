import { defineMessages, injectNotificationManager, useVIntl } from '@modrinth/ui'
import type { Ref } from 'vue'

import { readInstanceTarget } from '@/features/plus-install/instance-target'
import { loaderName } from '@/features/plus-install/loader-names'
import { hasInstalledName, loadInstalledIdentity } from '@/features/plus-mods/installed-names'
import { get } from '@/helpers/instance'
import {
	type CfCategory,
	type CfProject,
	plus_cf_files,
	plus_cf_install,
	plus_cf_install_options,
	plus_cf_installed,
	plus_cf_installed_in,
	plus_cf_installed_projects,
	plus_cf_plan_install,
} from '@/helpers/plus'
import { type ExternalInstallInstance, injectContentInstall } from '@/providers/content-install'

import { classSlugOf, errorText, installTargets, projectPath } from './project-adapter'
import { classInfo } from './provider-mapping'
import { fileDownload, requestWebsiteDownloads, switchCurseforgeFile } from './website-downloads'

const messages = defineMessages({
	installedTitle: { id: 'plus.curseforge.direct.installed', defaultMessage: 'Installed {name}' },
	installedText: {
		id: 'plus.curseforge.direct.installed.text',
		defaultMessage: 'Added to {instance}.',
	},
	installedWithDependencies: {
		id: 'plus.curseforge.direct.installed.dependencies',
		defaultMessage:
			'Added to {instance}, with {count, plural, one {# required project} other {# required projects}}.',
	},
	missingDependencies: {
		id: 'plus.curseforge.direct.missing-dependencies',
		defaultMessage: "It also needs {names}, which Pawrinth couldn't add.",
	},
	conflicts: {
		id: 'plus.curseforge.direct.conflicts',
		defaultMessage:
			"This version says it doesn't work with {count, plural, one {# project} other {# projects}} already in the instance.",
	},
	switchedTitle: { id: 'plus.curseforge.direct.switched', defaultMessage: 'Switched {name}' },
	alreadyElsewhere: {
		id: 'plus.curseforge.direct.already-elsewhere',
		defaultMessage:
			'{instance} already has this mod, installed from another site. Remove that copy first to use the CurseForge one.',
	},
	switchedText: {
		id: 'plus.curseforge.direct.switched.text',
		defaultMessage: 'It now uses {version}.',
	},
	failedTitle: { id: 'plus.curseforge.direct.failed', defaultMessage: "Couldn't install {name}" },
	noVersion: {
		id: 'plus.curseforge.direct.no-version',
		defaultMessage: 'CurseForge has no version of it for {target}.',
	},
	incompatible: {
		id: 'plus.curseforge.direct.incompatible',
		defaultMessage: "That version doesn't work with {instance}: {reason}.",
	},
	withdrawn: {
		id: 'plus.curseforge.direct.withdrawn',
		defaultMessage: "CurseForge doesn't offer that version any more.",
	},
	unknownVersion: {
		id: 'plus.curseforge.direct.unknown-version',
		defaultMessage:
			"Pawrinth couldn't tell which Minecraft version {instance} uses. Check it in the instance's settings.",
	},
	unknownLoader: {
		id: 'plus.curseforge.direct.unknown-loader',
		defaultMessage:
			"Pawrinth couldn't tell which mod loader {instance} uses. Check it in the instance's settings.",
	},
	noLoader: {
		id: 'plus.curseforge.direct.no-loader',
		defaultMessage: "{instance} has no mod loader, so mods can't run in it.",
	},
})

/**
 * Installs CurseForge content the way Modrinth content is installed: straight into the
 * current instance with the newest version that fits, or through the instance picker
 * when there's no instance yet.
 */
export function useCurseforgeInstall(classes: Ref<readonly CfCategory[]>) {
	const contentInstall = injectContentInstall()
	const { addNotification, handleError } = injectNotificationManager()
	const { formatMessage } = useVIntl()

	async function installToInstance(
		project: CfProject,
		instance: ExternalInstallInstance,
		fileId: number | null = null,
	): Promise<boolean> {
		const info = classInfo(classSlugOf(project, classes.value))
		const isMod = info.projectType === 'mod'
		const target = readInstanceTarget(instance)
		const fail = (text: string) => {
			addNotification({
				type: 'error',
				title: formatMessage(messages.failedTitle, { name: project.name }),
				text,
			})
			return false
		}
		if (target.status === 'unknown-version') {
			return fail(formatMessage(messages.unknownVersion, { instance: instance.name }))
		}
		if (isMod && target.status === 'unknown-loader') {
			return fail(formatMessage(messages.unknownLoader, { instance: instance.name }))
		}
		if (isMod && target.status === 'no-loader') {
			return fail(formatMessage(messages.noLoader, { instance: instance.name }))
		}

		let projectIds: string[] = []
		try {
			let chosen = fileId
			if (chosen === null) {
				const options = await plus_cf_install_options(instance.id, project.id, false, null)
				chosen = options.recommended_file_id
				if (chosen === null) {
					const targetName =
						isMod && target.loader
							? `${loaderName(target.loader)} ${target.gameVersion}`
							: `Minecraft ${target.gameVersion}`
					return fail(formatMessage(messages.noVersion, { target: targetName }))
				}
			}
			const plan = await plus_cf_plan_install(instance.id, project.id, chosen, null)
			if (!plan.can_download && !plan.website_only) return fail(formatMessage(messages.withdrawn))
			if (plan.compatibility.status === 'incompatible') {
				return fail(
					formatMessage(messages.incompatible, {
						instance: instance.name,
						reason: plan.compatibility.reason,
					}),
				)
			}

			if ((await plus_cf_installed_projects(instance.id)).includes(project.id)) {
				const current = (await plus_cf_installed(instance.id)).find(
					(file) => file.project_id === project.id,
				)
				if (current && current.file_id !== chosen) {
					if (!(await switchCurseforgeFile(instance.id, current.relative_path, project.id, chosen)))
						return false
					contentInstall.endExternalInstall(instance.id, [], true)
					addNotification({
						type: 'success',
						title: formatMessage(messages.switchedTitle, { name: project.name }),
						text: formatMessage(messages.switchedText, { version: plan.file.displayName }),
					})
				}
				return true
			}

			const identity = await loadInstalledIdentity(instance.id)
			if (
				identity.curseforge_ids.includes(project.id) ||
				hasInstalledName(new Set(identity.names), project.slug, project.name)
			) {
				return fail(formatMessage(messages.alreadyElsewhere, { instance: instance.name }))
			}

			const dependencies = plan.required.filter((item) => item.status === 'will_install')
			const onWebsite = plan.required.filter((item) => item.status === 'on_website')
			const unavailable = plan.required.filter((item) => item.status === 'unavailable')
			projectIds = [
				project.id,
				...[...dependencies, ...onWebsite].map((item) => item.project_id),
			].map((id) => `curseforge:${id}`)
			contentInstall.beginExternalInstall(
				instance.id,
				{
					id: projectIds[0],
					title: project.name,
					icon_url: project.logo?.thumbnailUrl ?? null,
					project_type: info.projectType,
				},
				plan.file.displayName,
			)
			for (const dependency of [...dependencies, ...onWebsite]) {
				contentInstall.beginExternalInstall(
					instance.id,
					{
						id: `curseforge:${dependency.project_id}`,
						title: dependency.name,
						project_type: 'mod',
					},
					dependency.file?.displayName,
				)
			}

			if (!plan.website_only)
				await plus_cf_install(instance.id, project.id, chosen, false, true, null)
			const websiteFiles = [
				...(plan.website_only
					? [
							fileDownload(
								instance.id,
								{ id: project.id, name: project.name, websiteUrl: project.links.websiteUrl },
								plan.file,
							),
						]
					: []),
				...onWebsite.flatMap((item) =>
					item.file
						? [
								fileDownload(
									instance.id,
									{ id: item.project_id, name: item.name, websiteUrl: item.website_url },
									item.file,
								),
							]
						: [],
				),
			]
			const notAdded = websiteFiles.length > 0 ? await requestWebsiteDownloads(websiteFiles) : []
			contentInstall.endExternalInstall(instance.id, projectIds, true)
			if (notAdded.some((item) => item.projectId === project.id)) return false

			const missing = [
				...unavailable.map((item) => item.name),
				...notAdded.map((item) => item.name),
			]
			const addedDependencies = dependencies.length + onWebsite.length - notAdded.length
			const text = [
				addedDependencies > 0
					? formatMessage(messages.installedWithDependencies, {
							instance: instance.name,
							count: addedDependencies,
						})
					: formatMessage(messages.installedText, { instance: instance.name }),
				missing.length > 0
					? formatMessage(messages.missingDependencies, { names: missing.join(', ') })
					: '',
				plan.conflicts.length > 0
					? formatMessage(messages.conflicts, { count: plan.conflicts.length })
					: '',
			]
				.filter(Boolean)
				.join(' ')
			addNotification({
				type: missing.length > 0 || plan.conflicts.length > 0 ? 'warning' : 'success',
				title: formatMessage(messages.installedTitle, { name: project.name }),
				text,
			})
			return true
		} catch (error) {
			if (projectIds.length > 0) contentInstall.endExternalInstall(instance.id, projectIds, false)
			return fail(errorText(error))
		}
	}

	/**
	 * Installs into `instanceId` without asking anything. Without an instance, Modrinth's
	 * instance picker opens, where an instance can be chosen or created.
	 */
	async function install(
		project: CfProject,
		options: { instanceId?: string | null; fileId?: number | null } = {},
	): Promise<boolean> {
		const fileId = options.fileId ?? null
		try {
			if (options.instanceId) {
				const instance = await get(options.instanceId)
				if (!instance) return false
				return await installToInstance(project, instance, fileId)
			}
			const info = classInfo(classSlugOf(project, classes.value))
			const [files, installedIn] = await Promise.all([
				plus_cf_files(project.id, null, null),
				plus_cf_installed_in(project.id).catch(() => []),
			])
			await contentInstall.showExternalInstallModal({
				projectId: `curseforge:${project.id}`,
				projectType: info.projectType,
				projectInfo: {
					title: project.name,
					iconUrl: project.logo?.thumbnailUrl ?? null,
					link: projectPath(project),
				},
				targets: installTargets(
					files.filter((file) => fileId === null || file.id === fileId),
					info.projectType,
				),
				installedInstanceIds: installedIn,
				installToInstance: (instance) => installToInstance(project, instance, fileId),
			})
			return false
		} catch (error) {
			handleError(error as Error)
			return false
		}
	}

	return { install, installToInstance }
}
