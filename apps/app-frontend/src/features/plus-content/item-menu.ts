import { ClipboardCopyIcon, CopyIcon, LibraryIcon } from '@modrinth/assets'
import {
	type ButtonMenuOption,
	commonMessages,
	type ContentItem,
	defineMessages,
	injectNotificationManager,
	useVIntl,
} from '@modrinth/ui'
import { type Ref, ref } from 'vue'

import type CopyContentModal from '@/features/plus-copy/copy-content-modal.vue'
import { addToLibrary } from '@/features/plus-mod-library/mod-library'
import type { LibraryMod } from '@/helpers/plus'
import type { GameInstance } from '@/helpers/types'

import type { ProviderContent } from './provider-content'

const messages = defineMessages({
	copyToInstance: {
		id: 'plus.copy.menu',
		defaultMessage: 'Copy to another instance',
	},
	addToLibrary: {
		id: 'plus.mod-library.add',
		defaultMessage: 'Add to my mod library',
	},
	addedToLibrary: {
		id: 'plus.mod-library.added',
		defaultMessage: 'Added {name} to your mod library',
	},
	alreadyInLibrary: {
		id: 'plus.mod-library.already',
		defaultMessage: '{name} is already in your mod library',
	},
})

/** Pawrinth's entries in the menu of each installed file. */
export function usePlusItemMenu(
	instance: Ref<GameInstance>,
	isServerInstance: Readonly<Ref<boolean>>,
	content: ProviderContent,
) {
	const { formatMessage } = useVIntl()
	const { addNotification, handleError } = injectNotificationManager()
	const copyContentModal = ref<InstanceType<typeof CopyContentModal> | null>(null)

	function copyItems(items: ContentItem[]): void {
		const paths = items.map((item) => item.file_path).filter((path): path is string => !!path)
		if (paths.length > 0) void copyContentModal.value?.show(instance.value.id, paths)
	}

	/** The mod library entry for a mod, from whichever site it came. */
	function libraryEntryOf(item: ContentItem): LibraryMod | null {
		if (item.project_type !== 'mod') return null
		const file = content.fileOf(item)
		if (file) {
			return file.project
				? {
						source: 'curseforge',
						project_id: String(file.project.id),
						name: file.project.name,
						slug: file.project.slug,
						icon_url: file.project.logo?.thumbnailUrl ?? null,
						auto_install: true,
					}
				: null
		}
		return item.project
			? {
					source: 'modrinth',
					project_id: item.project.id,
					name: item.project.title,
					slug: item.project.slug ?? null,
					icon_url: item.project.icon_url ?? null,
					auto_install: true,
				}
			: null
	}

	async function saveToLibrary(entry: LibraryMod): Promise<void> {
		try {
			const result = await addToLibrary(entry)
			addNotification({
				type: result.added ? 'success' : 'info',
				title: result.added
					? formatMessage(messages.addedToLibrary, { name: entry.name })
					: formatMessage(messages.alreadyInLibrary, { name: result.existing.name }),
			})
		} catch (error) {
			handleError(error as Error)
		}
	}

	function options(item: ContentItem): ButtonMenuOption[] {
		const libraryEntry = libraryEntryOf(item)
		const curseforgeUrl = content.fileOf(item)?.project?.links?.websiteUrl
		return [
			{
				id: 'copy-to-instance',
				label: formatMessage(messages.copyToInstance),
				icon: CopyIcon,
				shown: !!item.file_path && !isServerInstance.value,
				action: () => copyItems([item]),
			},
			{
				id: 'add-to-library',
				label: formatMessage(messages.addToLibrary),
				icon: LibraryIcon,
				shown: !!libraryEntry,
				action: () => {
					if (libraryEntry) void saveToLibrary(libraryEntry)
				},
			},
			{
				id: 'copy-curseforge-link',
				label: formatMessage(commonMessages.copyLinkButton),
				icon: ClipboardCopyIcon,
				shown: !!curseforgeUrl,
				action: () => void navigator.clipboard.writeText(curseforgeUrl ?? ''),
			},
		]
	}

	return { copyContentModal, copyItems, options }
}
