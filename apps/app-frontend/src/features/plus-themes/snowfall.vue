<script setup lang="ts">
import { useWindowFocus } from '@vueuse/core'
import { computed } from 'vue'

import { useTheme } from '@/composables/use-theme'

import { useThemeLibrary } from './theme-engine'
import { WINTER_THEME_ID } from './theme-presets'

const appTheme = useTheme()
const { selectedTheme } = useThemeLibrary()

const snowing = computed(
	() =>
		selectedTheme.value?.id === WINTER_THEME_ID &&
		selectedTheme.value.base === appTheme.active &&
		appTheme.advancedRendering,
)
/** Snow holds still while another window is in front, so it costs nothing next to a game. */
const focused = useWindowFocus()
</script>

<template>
	<div
		v-if="snowing"
		aria-hidden="true"
		class="snowfall"
		:class="{ paused: !focused }"
		data-snowfall
	>
		<div class="flakes far" />
		<div class="flakes middle" />
		<div class="flakes near" />
	</div>
</template>

<style scoped>
.snowfall {
	position: absolute;
	inset: 0;
	z-index: -1;
	overflow: hidden;
	contain: strict;
	pointer-events: none;
	border-top-left-radius: var(--radius-xl);
}

.flakes {
	--flake: rgba(255, 255, 255, 0.9);
	position: absolute;
	inset: calc(-1 * var(--tile)) 0 0;
	background-size: var(--tile) var(--tile);
	/* Twelve small steps a second look the same at this speed, and cost a fraction of moving on every frame. */
	animation: snow-fall var(--time) steps(var(--steps)) infinite;
}

.far {
	--tile: 230px;
	--time: 30s;
	--steps: 360;
	opacity: 0.35;
	background-image:
		radial-gradient(circle at 95% 53%, var(--flake) 0.8px, transparent 1.5px),
		radial-gradient(circle at 78% 27%, var(--flake) 0.8px, transparent 1.5px),
		radial-gradient(circle at 31% 25%, var(--flake) 0.8px, transparent 1.5px),
		radial-gradient(circle at 89% 91%, var(--flake) 0.8px, transparent 1.5px),
		radial-gradient(circle at 15% 94%, var(--flake) 0.8px, transparent 1.5px),
		radial-gradient(circle at 40% 96%, var(--flake) 0.8px, transparent 1.5px),
		radial-gradient(circle at 63% 96%, var(--flake) 0.8px, transparent 1.5px),
		radial-gradient(circle at 7% 70%, var(--flake) 0.8px, transparent 1.5px),
		radial-gradient(circle at 42% 67%, var(--flake) 0.8px, transparent 1.5px);
}

.middle {
	--tile: 340px;
	--time: 26s;
	--steps: 312;
	opacity: 0.5;
	background-image:
		radial-gradient(circle at 14% 91%, var(--flake) 1.3px, transparent 2.2px),
		radial-gradient(circle at 36% 82%, var(--flake) 1.3px, transparent 2.2px),
		radial-gradient(circle at 45% 43%, var(--flake) 1.3px, transparent 2.2px),
		radial-gradient(circle at 87% 50%, var(--flake) 1.3px, transparent 2.2px),
		radial-gradient(circle at 88% 8%, var(--flake) 1.3px, transparent 2.2px),
		radial-gradient(circle at 47% 12%, var(--flake) 1.3px, transparent 2.2px),
		radial-gradient(circle at 64% 68%, var(--flake) 1.3px, transparent 2.2px);
}

.near {
	--tile: 510px;
	--time: 22s;
	--steps: 264;
	opacity: 0.6;
	background-image:
		radial-gradient(circle at 37% 69%, var(--flake) 2px, transparent 3.4px),
		radial-gradient(circle at 35% 14%, var(--flake) 2px, transparent 3.4px),
		radial-gradient(circle at 84% 21%, var(--flake) 2px, transparent 3.4px),
		radial-gradient(circle at 86% 73%, var(--flake) 2px, transparent 3.4px),
		radial-gradient(circle at 14% 45%, var(--flake) 2px, transparent 3.4px);
}

.paused .flakes {
	animation-play-state: paused;
}

@keyframes snow-fall {
	to {
		transform: translateY(var(--tile));
	}
}

@media (prefers-reduced-motion: reduce) {
	.flakes {
		animation: none;
	}
}
</style>
