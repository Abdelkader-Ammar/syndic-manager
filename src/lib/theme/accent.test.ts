import { describe, expect, it } from 'vitest'
import { DEFAULT_ACCENT, contrastRatio, deriveAccent, normalizeHex } from './accent'

const SURFACE = { light: '#FFFFFF', dark: '#19191B' } as const

describe('normalizeHex', () => {
  it('uppercases a valid 6-digit hex', () => expect(normalizeHex('#f28c28')).toBe('#F28C28'))
  it('accepts a hex without #', () => expect(normalizeHex('f28c28')).toBe('#F28C28'))
  it('rejects a colour name', () => expect(normalizeHex('orange')).toBeNull())
  it('rejects a short hex', () => expect(normalizeHex('#12')).toBeNull())
  it('rejects empty input', () => expect(normalizeHex('')).toBeNull())
})

describe('contrastRatio', () => {
  it('is 21 for black on white', () => expect(contrastRatio('#000000', '#FFFFFF')).toBeCloseTo(21, 1))
  it('is 1 for identical colours', () => expect(contrastRatio('#2F55D4', '#2F55D4')).toBeCloseTo(1, 5))
})

describe('deriveAccent', () => {
  it('falls back to the default accent for invalid input', () => {
    expect(deriveAccent('orange-invalid', 'light').accent).toBe(DEFAULT_ACCENT)
    expect(deriveAccent('', 'dark').accent).toBe(DEFAULT_ACCENT)
  })

  for (const hex of ['#F28C28', '#FFD400', '#2F55D4', '#111111', '#E8772E']) {
    for (const mode of ['light', 'dark'] as const) {
      it(`${hex} in ${mode} keeps text readable`, () => {
        const t = deriveAccent(hex, mode)
        expect(t.accent).toBe(hex)
        expect(contrastRatio(t.onAccent, t.accent)).toBeGreaterThanOrEqual(4.5)
        expect(contrastRatio(t.accentInk, SURFACE[mode])).toBeGreaterThanOrEqual(4.5)
      })
    }
  }

  it('puts dark text on a light orange accent', () => {
    expect(deriveAccent('#F28C28', 'light').onAccent).toBe('#111111')
  })

  it('keeps money in and money out apart', () => {
    expect(deriveAccent('#E8772E', 'light').out).toBe('#3F3F46')
    expect(deriveAccent('#2F55D4', 'dark').out).toBe('#D4D4D8')
    expect(deriveAccent('#111111', 'light').out).toBe('#B7791F')
  })
})
