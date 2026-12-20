<script setup lang="ts">
import { useWinter } from './use-winter'
import { SCENERY, spruce } from './winter-art'

const { winter } = useWinter()
const small = spruce(9, 34, 4)
const tall = spruce(24, 32, 6)
</script>

<template>
	<svg v-if="winter" aria-hidden="true" class="drift" viewBox="0 0 32 48">
		<path :d="tall.tree + small.tree" :fill="SCENERY[winter].trees" />
		<path :d="tall.snow + small.snow" :fill="SCENERY[winter].treeSnow" />
		<path
			d="M0 33h4v-1h7v1h6v-1h3v-1h12v17h-32Z"
			:fill="winter === 'dark' ? SCENERY.dark.ground : SCENERY.light.hills"
		/>
		<path
			d="M0 33h4v-1h7v1h6v-1h3v-1h12v1h-12v1h-3v1h-6v-1h-7v1h-4Z"
			:fill="SCENERY[winter].hillEdge"
		/>
	</svg>
</template>

<style scoped>
.drift {
	position: absolute;
	inset: auto 0 0;
	z-index: -1;
	width: 100%;
	height: 6rem;
	pointer-events: none;
	shape-rendering: crispEdges;
}
</style>
