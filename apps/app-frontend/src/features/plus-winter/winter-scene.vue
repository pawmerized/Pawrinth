<script setup lang="ts">
import { useIntervalFn } from '@vueuse/core'
import { computed, ref, watch } from 'vue'

import Snowfall from './snowfall.vue'
import { useWinter } from './use-winter'
import {
	aurora,
	bulbs,
	disc,
	farGroundAt,
	GRIDS,
	gridShapes,
	groundAt,
	landscape,
	LIGHTS,
	lightWire,
	SCENE,
	SCENERY,
	snowLedge,
	spruce,
	stars,
} from './winter-art'

const { winter, still } = useWinter()
watch(
	winter,
	(theme) => {
		if (theme) document.documentElement.dataset.winter = theme
		else delete document.documentElement.dataset.winter
	},
	{ immediate: true },
)

const night = computed(() => winter.value === 'dark')
const colors = computed(() => SCENERY[winter.value ?? 'dark'])
const land = computed(() => landscape(colors.value))

const VIEW = `0 0 ${SCENE.width} ${SCENE.height}`
const CABIN = { x: 346, y: groundAt(358) - 15 }
const TREE_X = 394
const tree = spruce(TREE_X, groundAt(TREE_X) + 2, 7)
const TREE_TOP = groundAt(TREE_X) - 30
const TREE_BULBS = [
	[-1, 5, 0],
	[2, 9, 1],
	[-4, 11, 2],
	[0, 14, 3],
	[5, 16, 0],
	[-5, 19, 1],
	[2, 20, 2],
	[-2, 24, 3],
	[7, 25, 1],
	[-8, 27, 0],
	[3, 28, 3],
] as const
const BULB_FILLS = ['#ff6b6b', '#ffd166', '#7cc7ff', '#f4a6ff']
/** Snow on a snowy hill needs some shade in daylight, and reindeer some light at night. */
const standing = computed(() => {
	const shade = night.value ? undefined : { S: '#bfd8e5' }
	const draw = (grid: readonly string[]) => gridShapes(grid, shade)
	return [
		{ shapes: draw(GRIDS.cabin), x: CABIN.x, y: CABIN.y },
		{ shapes: draw(GRIDS.snowman), x: 418, y: groundAt(424) - 14 },
		{ shapes: draw(GRIDS.presents), x: 401, y: groundAt(406) - 6 },
		{ shapes: draw(GRIDS.lantern), x: 336, y: groundAt(338) - 8 },
		{ shapes: draw(GRIDS.lantern), x: 170, y: groundAt(172) - 8 },
		{ shapes: draw(GRIDS.fox), x: 68, y: groundAt(75) - 8 },
		{ shapes: draw(GRIDS.deer), x: 270, y: groundAt(277) - 12 },
		{ shapes: draw(GRIDS.fence), x: 318, y: groundAt(325) - 5 },
	]
})
const village = computed(() => {
	const draw = (grid: readonly string[]) =>
		gridShapes(grid, night.value ? undefined : { S: '#8fb3c6' })
	return [
		{ shapes: draw(GRIDS.house), x: 104, y: farGroundAt(109) - 7 },
		{ shapes: draw(GRIDS.tower), x: 119, y: farGroundAt(122) - 12 },
		{ shapes: draw(GRIDS.house), x: 130, y: farGroundAt(135) - 7 },
		{ shapes: draw(GRIDS.house), x: 145, y: farGroundAt(150) - 7 },
	]
})
const star = gridShapes(GRIDS.star)
const sleigh = computed(() => gridShapes(GRIDS.sleigh, { K: night.value ? '#b98a5e' : '#6b4a35' }))
const POND = { x: 206, y: SCENE.height - 7, half: 25 }

const sky = stars(5, 90)
const twinkling = stars(17, 26)
const curtains = [
	aurora(3, [
		[9, 43],
		[5, 17],
	]),
	aurora(9, [
		[11, 57],
		[4, 13],
	]),
]
const moon = disc(8)

const lights = bulbs()
const wire = lightWire()
const ledge = snowLedge(4, 120)

const SLEIGH_EVERY_MS = 90_000
const flying = ref(false)
useIntervalFn(() => (flying.value = winter.value !== null && !still.value), SLEIGH_EVERY_MS)
</script>

<template>
	<div v-if="winter" aria-hidden="true" class="winter" :class="[winter, { still }]">
		<template v-if="night">
			<svg class="sky">
				<rect
					v-for="(dot, i) in sky"
					:key="i"
					:x="`${dot.x}%`"
					:y="`${dot.y}%`"
					:width="dot.size"
					:height="dot.size"
					:opacity="dot.opacity"
					fill="#dff3ff"
				/>
			</svg>
			<svg class="sky twinkle">
				<rect
					v-for="(dot, i) in twinkling"
					:key="i"
					:x="`${dot.x}%`"
					:y="`${dot.y}%`"
					width="3"
					height="3"
					fill="#ffffff"
				/>
			</svg>
			<svg
				v-for="(curtain, i) in curtains"
				:key="i"
				class="aurora"
				:class="`aurora-${i}`"
				viewBox="0 0 480 64"
				preserveAspectRatio="none"
				:fill="i ? '#7c8cff' : '#4ade9f'"
			>
				<path v-for="band in curtain" :key="band.opacity" :d="band.d" :opacity="band.opacity" />
			</svg>
		</template>
		<div class="orb">
			<svg viewBox="-9 -9 18 18">
				<path :d="moon" :fill="night ? '#d8e8ef' : '#fff3c4'" />
				<template v-if="night">
					<path d="M-4 -4h3v3h-3ZM2 1h4v3h-4ZM-3 4h2v2h-2ZM3 -5h2v2h-2Z" fill="#b4cbd6" />
				</template>
			</svg>
		</div>
		<svg v-if="flying" class="sleigh" viewBox="0 0 56 12" @animationend="flying = false">
			<path v-for="shape in sleigh" :key="shape.fill" :d="shape.d" :fill="shape.fill" />
		</svg>
		<svg class="land" :viewBox="VIEW" preserveAspectRatio="xMidYMax slice">
			<path v-for="(shape, i) in land" :key="i" :d="shape.d" :fill="shape.fill" />
			<g
				v-for="(thing, i) in village"
				:key="i"
				:transform="`translate(${thing.x} ${thing.y})`"
				class="village"
			>
				<path v-for="shape in thing.shapes" :key="shape.fill" :d="shape.d" :fill="shape.fill" />
			</g>
			<g :transform="`translate(${POND.x} ${POND.y})`">
				<path
					:d="`M${-POND.half + 6} -4h${POND.half * 2 - 14}v1h7v2h4v3h-5v2h-9v1h${-POND.half * 2 + 24}v-1h-8v-2h-6v-3h5v-2h5Z`"
					:fill="colors.ice"
				/>
				<path
					d="M-14 -2h9v1h-9ZM-2 -1h16v1h-16ZM-8 2h12v1h-12ZM9 2h5v1h-5Z"
					:fill="colors.iceShine"
				/>
			</g>
			<path :d="tree.tree" :fill="night ? '#1c4a3c' : '#4f9278'" />
			<path :d="tree.snow" :fill="night ? '#8fb3bf' : '#ffffff'" />
			<rect
				v-for="[x, y, color] in TREE_BULBS"
				:key="`${x}-${y}`"
				:x="TREE_X + x"
				:y="TREE_TOP + y"
				width="1"
				height="1"
				:fill="BULB_FILLS[color]"
			/>
			<g :transform="`translate(${TREE_X - 2.5} ${TREE_TOP - 4})`">
				<path v-for="shape in star" :key="shape.fill" :d="shape.d" :fill="shape.fill" />
			</g>
			<g
				v-for="(thing, i) in standing"
				:key="i"
				:transform="`translate(${thing.x} ${thing.y})`"
				class="thing"
			>
				<path v-for="shape in thing.shapes" :key="shape.fill" :d="shape.d" :fill="shape.fill" />
			</g>
		</svg>
		<svg v-if="night" class="land glow" :viewBox="VIEW" preserveAspectRatio="xMidYMax slice">
			<defs>
				<radialGradient id="winter-glow">
					<stop offset="0" stop-color="#ffcf7a" stop-opacity="0.5" />
					<stop offset="1" stop-color="#ffb84d" stop-opacity="0" />
				</radialGradient>
			</defs>
			<ellipse :cx="CABIN.x + 14" :cy="CABIN.y + 14" rx="24" ry="11" fill="url(#winter-glow)" />
			<circle cx="338.5" :cy="groundAt(338) - 5.5" r="8" fill="url(#winter-glow)" />
			<circle cx="172.5" :cy="groundAt(172) - 5.5" r="8" fill="url(#winter-glow)" />
			<circle :cx="TREE_X" :cy="TREE_TOP - 2" r="6" fill="url(#winter-glow)" />
		</svg>
		<svg class="land smoke" :viewBox="VIEW" preserveAspectRatio="xMidYMax slice">
			<g :transform="`translate(${CABIN.x + 21} ${CABIN.y - 3})`" fill="#b9cdd6">
				<path d="M0 0h3v2h-3ZM1 -5h4v3h-4ZM4 -11h4v3h-4ZM2 -18h5v3h-5Z" opacity="0.45" />
			</g>
		</svg>
		<Snowfall :day="!night" :still="still" />
		<svg class="lights">
			<defs>
				<pattern
					id="winter-ledge"
					width="120"
					height="12"
					patternUnits="userSpaceOnUse"
					patternTransform="scale(2)"
				>
					<path :d="ledge.ice" :fill="night ? '#7fb6cc' : '#a9d8ea'" opacity="0.6" />
					<path :d="ledge.snow" :fill="night ? '#5f8798' : '#ffffff'" />
				</pattern>
				<pattern
					id="winter-wire"
					:width="LIGHTS.width"
					height="14"
					patternUnits="userSpaceOnUse"
					patternTransform="scale(2)"
				>
					<path :d="wire" :fill="night ? '#08151a' : '#4b6b61'" />
					<path v-for="(bulb, i) in lights" :key="i" :d="bulb.d" :fill="bulb.fill" opacity="0.35" />
				</pattern>
			</defs>
			<rect width="100%" height="28" fill="url(#winter-wire)" />
			<rect width="100%" height="24" fill="url(#winter-ledge)" />
		</svg>
		<svg v-for="group in 2" :key="group" class="lights blink" :class="`blink-${group}`">
			<defs>
				<pattern
					:id="`winter-bulbs-${group}`"
					:width="LIGHTS.width"
					height="14"
					patternUnits="userSpaceOnUse"
					patternTransform="scale(2)"
				>
					<template v-for="(bulb, i) in lights" :key="i">
						<template v-if="i % 2 === group - 1">
							<path :d="bulb.d" :fill="bulb.fill" />
						</template>
					</template>
				</pattern>
			</defs>
			<rect width="100%" height="28" :fill="`url(#winter-bulbs-${group})`" />
		</svg>
	</div>
</template>

<style scoped>
.winter {
	position: absolute;
	inset: 0;
	z-index: -1;
	overflow: hidden;
	contain: strict;
	pointer-events: none;
	border-top-left-radius: var(--radius-xl);
}

.dark {
	background: linear-gradient(#0a1720 0%, #0e1f28 45%, #16333f 100%);
}

.light {
	background: linear-gradient(#d3e8f3 0%, #e6f1f7 45%, #f4fafd 100%);
}

svg {
	position: absolute;
	display: block;
}

path,
rect {
	shape-rendering: crispEdges;
}

.sky {
	inset: 0;
	width: 100%;
	height: 60%;
}

.aurora {
	top: 0;
	width: 100%;
	height: 46%;
}

.aurora-1 {
	top: 6%;
}

.orb {
	position: absolute;
	top: 11%;
	right: calc(var(--right-bar-width, 0px) + 9%);
	width: 72px;
	height: 72px;
}

.orb::before {
	content: '';
	position: absolute;
	inset: -110px;
	background: radial-gradient(closest-side, rgba(200, 230, 245, 0.16), transparent);
}

.light .orb::before {
	background: radial-gradient(closest-side, rgba(255, 236, 170, 0.75), transparent);
}

.orb svg {
	inset: 0;
	width: 100%;
	height: 100%;
}

/* Dim enough to read text that ends up in front of it. */
.dark .orb svg {
	opacity: 0.6;
}

.land {
	inset: auto 0 0;
	width: 100%;
	height: min(540px, 72%);
}

.dark .thing {
	filter: brightness(0.82);
}

.dark .village {
	filter: brightness(0.5);
}

.light .village {
	opacity: 0.6;
}

.lights {
	top: 0;
	width: 100%;
	height: 28px;
}

.sleigh {
	top: 15%;
	left: 100%;
	width: 224px;
	height: 48px;
	animation: winter-sleigh 18s linear forwards;
}

.twinkle {
	animation: winter-fade 5s steps(4) infinite alternate;
}

.aurora {
	animation: winter-fade 16s steps(24) infinite alternate;
}

.aurora-1 {
	animation-duration: 23s;
	animation-direction: alternate-reverse;
}

.glow {
	animation: winter-glow 3s steps(3) infinite alternate;
}

.smoke {
	animation: winter-smoke 6s steps(18) infinite;
}

.blink {
	animation: winter-blink 2.4s steps(1) infinite;
}

.blink-2 {
	animation-delay: -1.2s;
}

.still * {
	animation-play-state: paused;
}

@keyframes winter-fade {
	from {
		opacity: 0.35;
	}
	to {
		opacity: 1;
	}
}

@keyframes winter-glow {
	from {
		opacity: 0.75;
	}
	to {
		opacity: 1;
	}
}

@keyframes winter-blink {
	0%,
	100% {
		opacity: 1;
	}
	50% {
		opacity: 0.15;
	}
}

@keyframes winter-smoke {
	from {
		transform: translate(0, 12px);
		opacity: 0;
	}
	30% {
		opacity: 0.9;
	}
	to {
		transform: translate(14px, -24px);
		opacity: 0;
	}
}

@keyframes winter-sleigh {
	from {
		transform: translate(0, 0);
	}
	50% {
		transform: translate(calc(-50vw - 112px), -40px);
	}
	to {
		transform: translate(calc(-100vw - 224px), 10px);
	}
}

@media (prefers-reduced-motion: reduce) {
	* {
		animation: none !important;
	}

	.sleigh {
		display: none;
	}

	.smoke {
		opacity: 0.8;
	}
}

/* A picture of someone's own takes the place of the scene. The snow and lights stay. */
:global(html.plus-has-background .winter) {
	background: none;
}

:global(html.plus-has-background .winter > :is(.sky, .aurora, .orb, .land)) {
	display: none;
}
</style>

<style>
/* Snow lies on cards and colored buttons. */
html[data-winter] {
	--winter-cap: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='64' height='8'%3E%3Cpath fill='%23cfe6f0' fill-opacity='0.34' shape-rendering='crispEdges' d='M0 0h2v4h-2zM2 0h4v6h-4zM6 0h4v4h-4zM10 0h4v2h-4zM14 0h2v4h-2zM16 0h2v6h-2zM18 0h4v8h-4zM22 0h2v6h-2zM24 0h4v4h-4zM28 0h2v2h-2zM30 0h4v4h-4zM34 0h2v6h-2zM36 0h2v4h-2zM38 0h4v2h-4zM42 0h4v4h-4zM46 0h4v6h-4zM50 0h2v8h-2zM52 0h2v6h-2zM54 0h2v4h-2zM56 0h4v2h-4zM60 0h4v4h-4z'/%3E%3C/svg%3E");
	--loading-bar-gradient: repeating-linear-gradient(
		-45deg,
		#f4fafc 0 8px,
		#d94a52 8px 16px
	) !important;
}

html[data-winter='light'] {
	--winter-cap: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='64' height='8'%3E%3Cpath fill='%23b9dcec' fill-opacity='0.9' shape-rendering='crispEdges' d='M0 0h2v4h-2zM2 0h4v6h-4zM6 0h4v4h-4zM10 0h4v2h-4zM14 0h2v4h-2zM16 0h2v6h-2zM18 0h4v8h-4zM22 0h2v6h-2zM24 0h4v4h-4zM28 0h2v2h-2zM30 0h4v4h-4zM34 0h2v6h-2zM36 0h2v4h-2zM38 0h4v2h-4zM42 0h4v4h-4zM46 0h4v6h-4zM50 0h2v8h-2zM52 0h2v6h-2zM54 0h2v4h-2zM56 0h4v2h-4zM60 0h4v4h-4z'/%3E%3C/svg%3E");
}

html[data-winter] :is(.card-surface, .button-frame--colored) {
	background-image: var(--winter-cap);
	background-repeat: repeat-x;
}

/* The scene only shines through the sidebar, which is mostly text. */
html[data-winter]:not(.plus-has-background) .app-sidebar {
	background-color: color-mix(in srgb, var(--surface-2) 80%, transparent);
}

html[data-winter] .button-frame--colored {
	--winter-cap: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='64' height='8'%3E%3Cpath fill='%23ffffff' fill-opacity='0.85' shape-rendering='crispEdges' d='M0 0h2v4h-2zM2 0h4v6h-4zM6 0h4v4h-4zM10 0h4v2h-4zM14 0h2v4h-2zM16 0h2v6h-2zM18 0h4v8h-4zM22 0h2v6h-2zM24 0h4v4h-4zM28 0h2v2h-2zM30 0h4v4h-4zM34 0h2v6h-2zM36 0h2v4h-2zM38 0h4v2h-4zM42 0h4v4h-4zM46 0h4v6h-4zM50 0h2v8h-2zM52 0h2v6h-2zM54 0h2v4h-2zM56 0h4v2h-4zM60 0h4v4h-4z'/%3E%3C/svg%3E");
}
</style>
