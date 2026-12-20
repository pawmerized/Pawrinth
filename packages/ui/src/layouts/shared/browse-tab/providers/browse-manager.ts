import type { Component, MaybeRef, Ref } from 'vue'
import type { RouteLocationRaw } from 'vue-router'

import { createContext } from '#ui/providers/create-context'
import type { FilterValue, ServerContentEnvironment } from '#ui/utils/search'

import type { BrowseViewState } from '../composables/use-browse-view-state'
import type {
	BrowseDisplayMode,
	BrowseHit,
	BrowseInstallCapability,
	BrowseInstanceSync,
	BrowseLockedFilterMessages,
	BrowseProjectTypeLink,
	BrowseSelection,
	BrowseTags,
	BrowseToggle,
	CardAction,
	ServerModpackContent,
} from '../types'

export interface BrowseManagerContext {
	view: BrowseViewState
	tags: Readonly<Ref<BrowseTags>>
	projectType: Readonly<Ref<string>>
	projectTypes?: Readonly<Ref<BrowseProjectTypeLink[]>>

	selection?: BrowseSelection
	install?: BrowseInstallCapability
	actions?: (hit: BrowseHit) => CardAction[]

	providedFilters?: Readonly<Ref<FilterValue[]>>
	hiddenFilterTypes?: Readonly<Ref<string[]>>
	lockedFilterMessages?: MaybeRef<BrowseLockedFilterMessages>
	toggles?: Readonly<Ref<BrowseToggle[]>>
	/** Only set while browsing from an instance. */
	instanceSync?: Readonly<Ref<BrowseInstanceSync | null>>
	serverEnvironment?: {
		selected: Ref<ServerContentEnvironment | null>
		shown: Readonly<Ref<boolean>>
	}

	links: {
		project: (hit: BrowseHit) => string | RouteLocationRaw
		server: (hit: BrowseHit) => string | RouteLocationRaw
		organization: (organizationId: string) => string | RouteLocationRaw
		/** Lets a provider link authors somewhere other than Modrinth. */
		author?: (hit: BrowseHit) => string | undefined
	}

	serverPings?: Readonly<Ref<Record<string, number | undefined>>>
	serverModpackContent?: (hit: BrowseHit) => ServerModpackContent | undefined

	display?: {
		mode: Readonly<Ref<BrowseDisplayMode>>
		cycle: () => void
	}
	preferences?: {
		advancedFiltersCollapsed: Ref<boolean>
		dismissedPhotosensitivityWarning: Ref<boolean>
	}
	filtersMenuOpen?: Ref<boolean>
	offline?: Readonly<Ref<boolean>>
	/** True when results couldn't be fetched, so an empty list isn't presented as "no results". */
	loadFailed?: Readonly<Ref<boolean>>
	/** Replaces the default message when there are no results, for sources that know why. */
	noResultsMessage?: Readonly<Ref<string | null>>
	loadingComponent?: Component

	onHover?: (hit: BrowseHit) => void
	onHoverEnd?: () => void
	onContextMenu?: (event: MouseEvent, hit: BrowseHit) => void
}

export const [injectBrowseManager, provideBrowseManager] = createContext<BrowseManagerContext>(
	'BrowsePageLayout',
	'browseManagerContext',
)
