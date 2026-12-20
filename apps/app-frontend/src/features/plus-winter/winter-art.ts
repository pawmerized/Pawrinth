import { runsPath } from '../plus-logos/logos'

/** The scene is drawn on a grid of square cells, like the logos, and scaled up without blurring. */
export const SCENE = { width: 480, height: 135 } as const

export interface Shape {
	d: string
	fill: string
}

/** Colors of everything wide enough to end up behind text. `readable` in the tests checks them. */
export const SCENERY = {
	dark: {
		farPeaks: '#14303b',
		farSnow: '#24485a',
		peaks: '#112833',
		peakSnow: '#1f4150',
		farTrees: '#0f262e',
		farTreeSnow: '#1d3d49',
		trees: '#0a1b21',
		treeSnow: '#2a4c59',
		hills: '#1a3743',
		hillEdge: '#305666',
		ground: '#152e38',
		groundEdge: '#2b4e5d',
		ice: '#1d4355',
		iceShine: '#34647a',
	},
	light: {
		farPeaks: '#cfe2ec',
		farSnow: '#f7fcff',
		peaks: '#bcd5e1',
		peakSnow: '#f2f9fc',
		farTrees: '#b4d0d6',
		farTreeSnow: '#e9f5f9',
		trees: '#9cc0c4',
		treeSnow: '#f7fcfe',
		hills: '#dcebf2',
		hillEdge: '#fbfeff',
		ground: '#eef7fb',
		groundEdge: '#ffffff',
		ice: '#b5dcea',
		iceShine: '#e6f6fc',
	},
} as const

export type Scenery = { [color in keyof (typeof SCENERY)['dark']]: string }

/** The same numbers every time, so the scene never changes between starts. */
function seeded(seed: number): () => number {
	let state = seed
	return () => {
		state = (state * 1664525 + 1013904223) % 4294967296
		return state / 4294967296
	}
}

function cells(x: number, y: number, width: number, height: number): string {
	return width > 0 && height > 0 ? `M${x} ${y}h${width}v${height}h${-width}Z` : ''
}

/** Height of a rolling skyline at `x`, in cells above the bottom. */
function skyline(x: number, base: number, waves: readonly [size: number, length: number][]) {
	return Math.round(
		waves.reduce((sum, [size, length], i) => sum + size * Math.sin(x / length + i * 1.7), base),
	)
}

/** Stepped mountains, with snow lying deeper the higher they get. */
export function mountains(
	seed: number,
	base: number,
	waves: readonly [number, number][],
	snowLine: number,
): { rock: string; snow: string } {
	const random = seeded(seed)
	const step = 3
	let rock = ''
	let snow = ''
	for (let x = 0; x < SCENE.width; x += step) {
		const height = Math.max(2, skyline(x, base, waves) + Math.round(random() * 3))
		const top = SCENE.height - height
		const depth = Math.max(0, Math.round((height - snowLine) / 2 + random() * 4))
		rock += cells(x, top, step, height)
		if (height > snowLine) snow += cells(x, top, step, Math.min(depth + 1, height))
	}
	return { rock, snow }
}

/** Rolling snow whose top edge catches the light. */
export function hills(base: number, waves: readonly [number, number][]) {
	let body = ''
	let edge = ''
	const step = 4
	for (let x = 0; x < SCENE.width; x += step) {
		const top = SCENE.height - skyline(x, base, waves)
		body += cells(x, top, step, SCENE.height - top)
		edge += cells(x, top, step, 1)
	}
	return { body, edge }
}

/** A spruce in tiers, as tall as `tiers` says, standing on `ground`. */
export function spruce(x: number, ground: number, tiers: number): { tree: string; snow: string } {
	const rowsPerTier = 4
	const height = tiers * rowsPerTier
	let tree = cells(x - 1, ground - 2, 2, 3)
	let snow = cells(x - 1, ground - 3 - height, 2, 1)
	for (let row = 0; row < height; row++) {
		const tier = Math.floor(row / rowsPerTier)
		const half = 1 + tier + (row % rowsPerTier)
		const y = ground - 2 - height + row
		tree += cells(x - half, y, half * 2, 1)
		if (row % rowsPerTier === rowsPerTier - 1) {
			snow += cells(x - half, y, 2, 1) + cells(x + half - 3, y, 2, 1)
		} else if (row % rowsPerTier === 1) {
			snow += cells(x - half, y, half, 1)
		}
	}
	return { tree, snow }
}

/** A line of spruces along a hill, leaving out the clearings. */
export function forest(
	seed: number,
	gap: number,
	tiers: readonly [least: number, most: number],
	ground: (x: number) => number,
	clearings: readonly [from: number, to: number][] = [],
): { tree: string; snow: string } {
	const random = seeded(seed)
	let tree = ''
	let snow = ''
	for (let x = 2; x < SCENE.width; x += Math.round(gap * (0.6 + random()))) {
		const size = tiers[0] + Math.floor(random() * (tiers[1] - tiers[0] + 1))
		if (clearings.some(([from, to]) => x > from && x < to)) continue
		const one = spruce(x, ground(x), size)
		tree += one.tree
		snow += one.snow
	}
	return { tree, snow }
}

export const GRIDS = {
	cabin: [
		'....................SSSS....',
		'....................CCCC....',
		'........SSSSSSSS....CccC....',
		'......SSSSSSSSSSSS..CCCC....',
		'.....SSSSSSSSSSSSSSSCccC....',
		'....SSSSSSSSSSSSSSSSSSSS....',
		'...SSSSSSSSSSSSSSSSSSSSSS...',
		'..SSSSSSSSSSSSSSSSSSSSSSSS..',
		'.SSRRRRRRRRRRRRRRRRRRRRRRSS.',
		'.S.LLLLLLLLLLLLLLLLLLLLLL.S.',
		'...llllllllllllllllllllll...',
		'...LLYYYYLLDDDDDDLLYYYYLL...',
		'...llYWYYllDDGGDDllYWYYll...',
		'...LLYYYYLLDGBBGDLLYYYYLL...',
		'...llYWYYllDDGGDDllYWYYll...',
		'...LLYYYYLLDdDDdDLLYYYYLL...',
		'...llllllllDDDDDDllllllll...',
		'..SSSSSSSSSDDDDDDSSSSSSSSS..',
	],
	snowman: [
		'....KKKKK....',
		'....KKKKK....',
		'...RRRRRRR...',
		'..KKKKKKKKK..',
		'....SSSSS....',
		'...SKSSKSS...',
		'...SSSOOOO...',
		'...SSKKSSS...',
		'...GGGGGGG...',
		'N..SGGSSSS..N',
		'.NSSGGSSSSSN.',
		'..SSGSKSSSS..',
		'..SSSSSSSSS..',
		'.SSSSSKSSSSS.',
		'.SSSSSSSSSSS.',
		'.SSSSSKSSSSS.',
		'..SSSSSSSSS..',
	],
	fox: [
		'.F...F........',
		'.FF.FF........',
		'.FFFFF......FF',
		'.FKFKF.....FFS',
		'.SFFFS....FFSS',
		'..SKSFFFFFFFS.',
		'...FFFFFFFFF..',
		'...FSFFFFFF...',
		'...FF.F.FF.F..',
		'...KK.K.KK.K..',
	],
	deer: [
		'N.N.N.N.......',
		'NNN.NNN.......',
		'..NNN.........',
		'.FFF..........',
		'KFKFF.........',
		'.FFFF.......S.',
		'...FFFFFFFFFF.',
		'...FFFFSFFSFF.',
		'...SFFFFFFFFF.',
		'....FFFFFFFF..',
		'....F.F..F.F..',
		'....F.F..F.F..',
		'....F.F..F.F..',
		'....K.K..K.K..',
	],
	fence: [
		'.SS....SS....SS.',
		'.LL....LL....LL.',
		'SLLSSSSLLSSSSLLS',
		'LLLLLLLLLLLLLLLL',
		'.ll....ll....ll.',
		'LLLLLLLLLLLLLLLL',
		'.ll....ll....ll.',
	],
	house: [
		'...SSSS.C.',
		'..SSSSSSC.',
		'.SSSSSSSS.',
		'SSSSSSSSSS',
		'.llllllll.',
		'.lYYllYYl.',
		'.lYYllYYl.',
		'.llllllll.',
	],
	tower: [
		'...S...',
		'..SSS..',
		'..SSS..',
		'.SSSSS.',
		'.SSSSS.',
		'.lllll.',
		'.llYll.',
		'.lYYYl.',
		'.lllll.',
		'.llYll.',
		'.llYll.',
		'.lllll.',
		'.llDll.',
		'.llDll.',
	],
	lantern: [
		'.KKK.',
		'KYYYK',
		'KYWYK',
		'KYYYK',
		'.KKK.',
		'..K..',
		'..K..',
		'..K..',
		'..K..',
		'.KKK.',
	],
	presents: [
		'....r.r.......',
		'.....r........',
		'..RRRYRRR.....',
		'..RRRYRRR.b.b.',
		'..YYYYYYY..b..',
		'..RRRYRRR.GGSG',
		'..RRRYRRR.GGSG',
		'..RRRYRRR.GGSG',
	],
	star: ['..Y..', '.YYY.', 'YYWYY', '.YYY.', '.Y.Y.'],
	sleigh: [
		'......K.K..........K.K..........K.K.....................',
		'......KKK..........KKK..........KKK.................RR..',
		'.......K............K............K.................RRSS.',
		'......KKK..........KKK..........KKK...............RRR...',
		'.....KKKKK........KKKKK........KKKKK..............SSS...',
		'....OKKK.........KKKK.........KKKK.......K.......RRRR.K.',
		'.......KKKKKKK......KKKKKKK......KKKKKKK.KK.BBB.RRRRRKK.',
		'.......KKKKKKKYYYYYYKKKKKKKYYYYYYKKKKKKKYYYKKKKKKKKKKKK.',
		'.......KKKKKKK......KKKKKKK......KKKKKKK...KKKKKKKKKKK..',
		'......K.K..K.K.....K.K..K.K.....K.K..K.K....KKKKKKKKK...',
		'.....K..K..K..K...K..K..K..K...K..K..K..K.K..K.....K....',
		'...........................................KKKKKKKKKKKKK',
	],
	hat: [
		'......WW..',
		'....RRWW..',
		'...RRRR...',
		'..RRRRRR..',
		'.RRRRRRR..',
		'.RRRRRRRR.',
		'WWWWWWWWWW',
		'WWWWWWWWWW',
	],
} as const

const COLORS: Record<string, string> = {
	S: '#dcecf3',
	C: '#6b4a45',
	c: '#57393a',
	R: '#c23b43',
	r: '#e8636c',
	L: '#7a5540',
	l: '#694735',
	D: '#4a3026',
	d: '#5d3d30',
	Y: '#ffd27a',
	W: '#ffffff',
	G: '#2f8f5b',
	B: '#d94a52',
	b: '#8fd6a9',
	K: '#22303a',
	O: '#f2a65a',
	N: '#5a4236',
	F: '#e08a4a',
}

/** Turns a grid into one path per color, with one unit per cell. `colors` replaces some of them. */
export function gridShapes(grid: readonly string[], colors: Record<string, string> = {}): Shape[] {
	const letters = new Set(grid.join('').replaceAll('.', ''))
	return [...letters].map((letter) => ({
		d: runsPath(grid, (cell) => cell === letter, 1),
		fill: colors[letter] ?? COLORS[letter],
	}))
}

const FAR_HILL = [
	26,
	[
		[5, 47],
		[3, 19],
	],
] as const satisfies [number, [number, number][]]
const NEAR_HILL = [
	13,
	[
		[4, 61],
		[2, 23],
	],
] as const satisfies [number, [number, number][]]

const onHill =
	([base, waves]: readonly [number, [number, number][]]) =>
	(x: number) =>
		SCENE.height - skyline(x, base, waves)

export const groundAt = onHill(NEAR_HILL)
export const farGroundAt = onHill(FAR_HILL)
/** Where the houses on the far hill stand. */
const VILLAGE: [number, number] = [102, 158]

/** Where the cabin, pond and animals stand, so no tree grows through them. */
const CLEARINGS: [number, number][] = [
	[58, 92],
	[176, 236],
	[262, 292],
	[318, 440],
]

/** Everything wide, from the back to the front. */
export function landscape(colors: Scenery): Shape[] {
	const far = mountains(
		7,
		56,
		[
			[17, 41],
			[9, 17],
			[4, 7],
		],
		52,
	)
	const near = mountains(
		23,
		40,
		[
			[11, 33],
			[7, 13],
			[3, 5],
		],
		42,
	)
	const farTrees = forest(11, 11, [2, 3], (x) => farGroundAt(x) + 2, [VILLAGE])
	const farHill = hills(...FAR_HILL)
	const trees = forest(31, 17, [3, 6], (x) => groundAt(x) + 2, CLEARINGS)
	const ground = hills(...NEAR_HILL)
	return [
		{ d: far.rock, fill: colors.farPeaks },
		{ d: far.snow, fill: colors.farSnow },
		{ d: near.rock, fill: colors.peaks },
		{ d: near.snow, fill: colors.peakSnow },
		{ d: farTrees.tree, fill: colors.farTrees },
		{ d: farTrees.snow, fill: colors.farTreeSnow },
		{ d: farHill.body, fill: colors.hills },
		{ d: farHill.edge, fill: colors.hillEdge },
		{ d: trees.tree, fill: colors.trees },
		{ d: trees.snow, fill: colors.treeSnow },
		{ d: ground.body, fill: colors.ground },
		{ d: ground.edge, fill: colors.groundEdge },
	]
}

export interface Star {
	x: number
	y: number
	size: number
	opacity: number
}

/** Stars over a sky of 100 by 100, thinning out toward the mountains. */
export function stars(seed: number, count: number): Star[] {
	const random = seeded(seed)
	return Array.from({ length: count }, () => ({
		x: Number((random() * 100).toFixed(2)),
		y: Number((random() ** 1.6 * 100).toFixed(2)),
		size: random() > 0.82 ? 3 : 2,
		opacity: Number((0.25 + random() * 0.6).toFixed(2)),
	}))
}

/** How bright each band of the northern lights is, from its lower edge up. */
const AURORA_BANDS = [0.05, 0.13, 0.2, 0.16, 0.11, 0.07, 0.04, 0.02]

/** One curtain of northern lights: bands that follow the same wave and fade out upward. */
export function aurora(
	seed: number,
	waves: readonly [number, number][],
): { d: string; opacity: number }[] {
	const random = seeded(seed)
	const step = 3
	const bands = AURORA_BANDS.map((opacity) => ({ d: '', opacity }))
	for (let x = 0; x < SCENE.width; x += step) {
		const tall = 2 + Math.round(1 + Math.sin(x / 29) + random())
		let y = 40 + skyline(x, 0, waves)
		for (const band of bands) {
			y -= tall
			band.d += cells(x, y, step, tall)
		}
	}
	return bands
}

/** A filled circle of cells around the origin. */
export function disc(radius: number): string {
	let d = ''
	for (let y = -radius; y < radius; y++) {
		const half = Math.round(Math.sqrt(radius * radius - (y + 0.5) ** 2))
		d += cells(-half, y, half * 2, 1)
	}
	return d
}

/** The light string repeats every `LIGHTS.width` cells. Its wire sags between two hooks. */
export const LIGHTS = { width: 112, bulbs: 8 } as const

export function sag(x: number): number {
	const along = (x % (LIGHTS.width / 2)) / (LIGHTS.width / 2)
	return Math.round(2 + 24 * along * (1 - along))
}

export function lightWire(): string {
	let d = ''
	for (let x = 0; x < LIGHTS.width; x++) {
		const next = x + 1 < LIGHTS.width ? sag(x + 1) : sag(0)
		const top = Math.min(sag(x), next)
		d += cells(x, top, 1, Math.max(1, Math.abs(next - sag(x))))
	}
	return d
}

const BULB_COLORS = ['#ff6b6b', '#ffd166', '#6ee7a8', '#7cc7ff', '#f4a6ff']

export function bulbs(): (Shape & { x: number; y: number })[] {
	const gap = LIGHTS.width / LIGHTS.bulbs
	return Array.from({ length: LIGHTS.bulbs }, (_, i) => {
		const x = Math.round(gap / 2 + i * gap)
		const y = sag(x) + 1
		return {
			x,
			y,
			d: cells(x - 1, y + 1, 3, 2) + cells(x, y + 3, 1, 1),
			fill: BULB_COLORS[i % BULB_COLORS.length],
		}
	})
}

/** Snow lying along an edge, with icicles under it, repeating every `width` cells. */
export function snowLedge(seed: number, width: number): { snow: string; ice: string } {
	const random = seeded(seed)
	let snow = ''
	let ice = ''
	for (let x = 0; x < width; x += 2) {
		const depth = 1 + Math.round(1 + Math.sin((x / width) * Math.PI * 6) + random())
		snow += cells(x, 0, 2, depth)
		if (random() > 0.78) {
			const length = 2 + Math.round(random() * 4)
			ice += cells(x, depth, 2, Math.ceil(length / 2)) + cells(x, depth, 1, length)
		}
	}
	return { snow, ice }
}
