<script setup lang="ts">
defineProps<{
	/** Daylight needs darker flakes to show on a pale sky. */
	day: boolean
	still: boolean
}>()
</script>

<template>
	<div class="snowfall" :class="{ day, still }">
		<div class="flakes far" />
		<div class="flakes middle" />
		<div class="flakes near" />
	</div>
</template>

<style scoped>
.snowfall {
	position: absolute;
	inset: 0;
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
	opacity: 0.5;
	background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='510' height='510'%3E%3Cpath fill='%23fff' shape-rendering='crispEdges' d='M70 40h2v2h-2zM66 42h2v2h-2zM70 42h2v2h-2zM74 42h2v2h-2zM68 44h6v2h-6zM62 46h2v2h-2zM70 46h2v2h-2zM78 46h2v2h-2zM64 48h2v2h-2zM70 48h2v2h-2zM76 48h2v2h-2zM60 50h22v2h-22zM64 52h2v2h-2zM70 52h2v2h-2zM76 52h2v2h-2zM62 54h2v2h-2zM70 54h2v2h-2zM78 54h2v2h-2zM68 56h6v2h-6zM66 58h2v2h-2zM70 58h2v2h-2zM74 58h2v2h-2zM70 60h2v2h-2zM336 120h2v2h-2zM332 122h2v2h-2zM336 122h2v2h-2zM340 122h2v2h-2zM334 124h6v2h-6zM330 126h14v2h-14zM334 128h6v2h-6zM332 130h2v2h-2zM336 130h2v2h-2zM340 130h2v2h-2zM336 132h2v2h-2zM196 290h2v2h-2zM192 292h2v2h-2zM196 292h2v2h-2zM200 292h2v2h-2zM194 294h6v2h-6zM190 296h14v2h-14zM194 298h6v2h-6zM192 300h2v2h-2zM196 300h2v2h-2zM200 300h2v2h-2zM196 302h2v2h-2zM410 370h2v2h-2zM406 372h2v2h-2zM410 372h2v2h-2zM414 372h2v2h-2zM408 374h6v2h-6zM402 376h2v2h-2zM410 376h2v2h-2zM418 376h2v2h-2zM404 378h2v2h-2zM410 378h2v2h-2zM416 378h2v2h-2zM400 380h22v2h-22zM404 382h2v2h-2zM410 382h2v2h-2zM416 382h2v2h-2zM402 384h2v2h-2zM410 384h2v2h-2zM418 384h2v2h-2zM408 386h6v2h-6zM406 388h2v2h-2zM410 388h2v2h-2zM414 388h2v2h-2zM410 390h2v2h-2zM46 430h2v2h-2zM42 432h2v2h-2zM46 432h2v2h-2zM50 432h2v2h-2zM44 434h6v2h-6zM40 436h14v2h-14zM44 438h6v2h-6zM42 440h2v2h-2zM46 440h2v2h-2zM50 440h2v2h-2zM46 442h2v2h-2z'/%3E%3C/svg%3E");
}

.day .flakes {
	--flake: rgba(110, 160, 188, 0.9);
}

.day .near {
	background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='510' height='510'%3E%3Cpath fill='%236ea0bc' shape-rendering='crispEdges' d='M70 40h2v2h-2zM66 42h2v2h-2zM70 42h2v2h-2zM74 42h2v2h-2zM68 44h6v2h-6zM62 46h2v2h-2zM70 46h2v2h-2zM78 46h2v2h-2zM64 48h2v2h-2zM70 48h2v2h-2zM76 48h2v2h-2zM60 50h22v2h-22zM64 52h2v2h-2zM70 52h2v2h-2zM76 52h2v2h-2zM62 54h2v2h-2zM70 54h2v2h-2zM78 54h2v2h-2zM68 56h6v2h-6zM66 58h2v2h-2zM70 58h2v2h-2zM74 58h2v2h-2zM70 60h2v2h-2zM336 120h2v2h-2zM332 122h2v2h-2zM336 122h2v2h-2zM340 122h2v2h-2zM334 124h6v2h-6zM330 126h14v2h-14zM334 128h6v2h-6zM332 130h2v2h-2zM336 130h2v2h-2zM340 130h2v2h-2zM336 132h2v2h-2zM196 290h2v2h-2zM192 292h2v2h-2zM196 292h2v2h-2zM200 292h2v2h-2zM194 294h6v2h-6zM190 296h14v2h-14zM194 298h6v2h-6zM192 300h2v2h-2zM196 300h2v2h-2zM200 300h2v2h-2zM196 302h2v2h-2zM410 370h2v2h-2zM406 372h2v2h-2zM410 372h2v2h-2zM414 372h2v2h-2zM408 374h6v2h-6zM402 376h2v2h-2zM410 376h2v2h-2zM418 376h2v2h-2zM404 378h2v2h-2zM410 378h2v2h-2zM416 378h2v2h-2zM400 380h22v2h-22zM404 382h2v2h-2zM410 382h2v2h-2zM416 382h2v2h-2zM402 384h2v2h-2zM410 384h2v2h-2zM418 384h2v2h-2zM408 386h6v2h-6zM406 388h2v2h-2zM410 388h2v2h-2zM414 388h2v2h-2zM410 390h2v2h-2zM46 430h2v2h-2zM42 432h2v2h-2zM46 432h2v2h-2zM50 432h2v2h-2zM44 434h6v2h-6zM40 436h14v2h-14zM44 438h6v2h-6zM42 440h2v2h-2zM46 440h2v2h-2zM50 440h2v2h-2zM46 442h2v2h-2z'/%3E%3C/svg%3E");
}

.still .flakes {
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
