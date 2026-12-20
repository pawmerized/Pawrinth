import { describe, expect, it } from 'vitest'

import { contrastRatio } from '../plus-themes/theme-model'
import { SNOW_DAY_THEME_ID, THEME_PRESETS, WINTER_THEME_ID } from '../plus-themes/theme-presets'
import { bulbs, GRIDS, gridShapes, landscape, LIGHTS, sag, SCENERY } from './winter-art'

const palette = (id: string) => THEME_PRESETS.find((theme) => theme.id === id)!.palette

describe('winter scene', () => {
	it.each([
		['dark', WINTER_THEME_ID],
		['light', SNOW_DAY_THEME_ID],
	] as const)('keeps text readable in front of the %s landscape', (base, id) => {
		const { text, textMuted } = palette(id)
		for (const [name, color] of Object.entries(SCENERY[base])) {
			expect(contrastRatio(text, color), `text on ${name}`).toBeGreaterThanOrEqual(4.5)
			expect(contrastRatio(textMuted, color), `muted text on ${name}`).toBeGreaterThanOrEqual(3)
		}
	})

	it('draws the same scene every time, without broken numbers', () => {
		const scene = landscape(SCENERY.dark)
		expect(scene).toEqual(landscape(SCENERY.dark))
		for (const { d } of scene) expect(d).toMatch(/^(M-?\d+ -?\d+h\d+v\d+h-\d+Z)+$/)
	})

	it('has even rows and a color for every cell', () => {
		for (const [name, grid] of Object.entries(GRIDS)) {
			expect(new Set(grid.map((row) => row.length)).size, name).toBe(1)
			for (const shape of gridShapes(grid)) expect(shape.fill, name).toBeTruthy()
		}
	})

	it('hangs lights that join up where the string repeats', () => {
		expect(sag(LIGHTS.width)).toBe(sag(0))
		for (const bulb of bulbs()) {
			expect(bulb.x).toBeGreaterThan(1)
			expect(bulb.x).toBeLessThan(LIGHTS.width - 2)
		}
	})
})
