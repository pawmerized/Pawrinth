import { createRouter, createWebHistory } from 'vue-router'
/**
 * Loads each page when its route is visited.
 */
export default new createRouter({
	history: createWebHistory(),
	routes: [
		{
			path: '/',
			name: 'Home',
			component: () => import('@/features/library/pages/library-page/index.vue'),
			meta: {
				manualScroll: true,
			},
		},
		{
			// A spare pop-out waits here, showing nothing, until a middle click gives it a page.
			path: '/pop-out',
			name: 'PopOut',
			component: { render: () => null },
		},
		{
			path: '/browse/:projectType',
			name: 'Discover content',
			component: () => import('@/features/browse/pages/BrowsePage.vue'),
			meta: {
				saveScroll: true,
			},
		},
		{
			path: '/skins',
			name: 'Skin selector',
			component: () => import('@/pages/Skins.vue'),
		},
		{
			path: '/screenshots',
			name: 'Screenshots',
			component: () => import('@/pages/Screenshots.vue'),
		},
		{
			path: '/user/:user/:projectType?',
			name: 'User',
			component: () => import('@/pages/User.vue'),
		},
		{
			path: '/:projectType(mod|plugin|datapack|resourcepack|shader|modpack)/:id/:rest(.*)*',
			redirect: (to) => {
				const rest = to.params.rest ? `/${[].concat(to.params.rest).join('/')}` : ''
				return { path: `/project/${to.params.id}${rest}`, query: to.query, hash: to.hash }
			},
		},
		{
			path: '/project/:id',
			name: 'Project',
			component: () => import('@/pages/project/Index.vue'),
			props: true,
			children: [
				{
					path: '',
					name: 'Description',
					component: () => import('@/pages/project/Description.vue'),
				},
				{
					path: 'versions',
					name: 'Versions',
					component: () => import('@/pages/project/Versions.vue'),
				},
				{
					path: 'version/:version',
					name: 'Version',
					component: () => import('@/pages/project/Version.vue'),
					props: true,
				},
				{
					path: 'gallery',
					name: 'Gallery',
					component: () => import('@/pages/project/Gallery.vue'),
				},
			],
		},
		{
			path: '/organization/:id',
			name: 'Organization',
			component: () => import('@/pages/Organization.vue'),
		},
		{
			path: '/curseforge/project/:id/:tab?',
			name: 'CurseForge project',
			component: () => import('@/features/plus-curseforge/project-page.vue'),
			meta: {
				saveScroll: true,
			},
		},
		{
			path: '/curseforge/author/:authorId/:classSlug?',
			name: 'CurseForge author',
			component: () => import('@/features/plus-curseforge/author-page.vue'),
			meta: {
				saveScroll: true,
			},
		},
		{
			path: '/curseforge/:classSlug',
			name: 'Discover on CurseForge',
			component: () => import('@/features/plus-curseforge/browse-page.vue'),
			meta: {
				saveScroll: true,
			},
		},
		{
			path: '/technic',
			name: 'Discover on Technic',
			component: () => import('@/features/plus-technic/browse-page.vue'),
			meta: {
				saveScroll: true,
			},
		},
		{
			path: '/horizon/:kind',
			name: 'Discover on Horizon',
			component: () => import('@/features/plus-horizon/browse-page.vue'),
			meta: {
				saveScroll: true,
			},
		},
		{
			path: '/technic/pack/:slug',
			name: 'Technic pack',
			component: () => import('@/features/plus-technic/pack-page.vue'),
			meta: {
				saveScroll: true,
			},
		},
		{
			path: '/instance/:id',
			name: 'Instance',
			component: () => import('@/pages/instance/layout.vue'),
			children: [
				{
					path: 'worlds',
					name: 'InstanceWorlds',
					component: () => import('@/features/instances/pages/quickplay-page/index.vue'),
				},
				{
					path: 'share',
					name: 'InstanceShare',
					component: () => import('@/pages/instance/share/index.vue'),
				},
				{
					path: '',
					name: 'InstanceContent',
					component: () => import('@/features/instances/pages/ContentPage.vue'),
					meta: {
						saveScroll: true,
					},
				},
				{
					path: 'projects/:type',
					name: 'InstanceContentFilter',
					component: () => import('@/features/instances/pages/ContentPage.vue'),
					meta: {
						saveScroll: true,
					},
				},
				{
					path: 'files',
					name: 'InstanceFiles',
					component: () => import('@/pages/instance/files/index.vue'),
				},
				{
					path: 'screenshots',
					name: 'InstanceScreenshots',
					component: () => import('@/pages/instance/screenshots/index.vue'),
				},
				{
					path: 'logs',
					name: 'InstanceLogs',
					component: () => import('@/pages/instance/logs/index.vue'),
					meta: {
						renderMode: 'fill',
					},
				},
			],
		},
	],
	linkActiveClass: 'router-link-active',
	linkExactActiveClass: 'router-link-exact-active',
})
