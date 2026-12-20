import { type BrowseManagerContext, type BrowseViewState, provideBrowseManager } from '@modrinth/ui'
import { computed, ref } from 'vue'

/** Other sites' filters and results only roughly match Modrinth's types, so just the names are checked. */
type Loose<T> = { [Key in keyof T]?: unknown }

interface ProviderBrowse extends Loose<Omit<BrowseManagerContext, 'view' | 'links'>> {
	view: Loose<BrowseViewState>
	links: Loose<BrowseManagerContext['links']>
}

/** Shows another site's search in Modrinth's browse layout. What only Modrinth has stays empty. */
export function provideProviderBrowse({ view, links, ...context }: ProviderBrowse): void {
	provideBrowseManager({
		tags: ref({ gameVersions: [], loaders: [], categories: [] }),
		...context,
		links: { server: () => '', organization: () => '', ...links },
		view: {
			isServerType: computed(() => false),
			filterTypes: computed(() => []),
			filters: ref([]),
			toggledGroups: ref([]),
			overriddenProvidedFilterTypes: ref([]),
			layout: computed(() => 'list'),
			deprioritizedTags: computed(() => []),
			excludeLoaders: computed(() => false),
			linkOverridesAdvancedPrefs: ref(false),
			applySavedAdvancedPrefs: () => {},
			onFilterChange: () => {},
			ready: async () => {},
			...view,
		},
	} as never)
}
