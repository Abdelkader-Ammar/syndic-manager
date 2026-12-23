// Derives readable accent tokens from one user-chosen hex colour (spec §9.2).
import { formatHex, oklch, parse, wcagContrast } from 'culori'

export const DEFAULT_ACCENT = '#2F55D4'

export type Mode = 'light' | 'dark'

export interface AccentTokens {
  /** Fill colour for primary buttons, selection, the key figure. Always the user's colour. */
  accent: string
  /** Text/icon colour placed on top of `accent`. */
  onAccent: string
  /** Accent-coloured text/links on the page surface (≥ 4.5:1). */
  accentInk: string
  /** Translucent tint for selected rows and soft backgrounds. */
  accentSoft: string
  /** Money going out, next to `accent` for money coming in. */
  out: string
}

/** Surfaces the ink is checked against: light card and dark card from the graphite ramp. */
const SURFACE: Record<Mode, string> = { light: '#FFFFFF', dark: '#19191B' }
const MIN_CONTRAST = 4.5

export function normalizeHex(input: string): string | null {
  const m = /^#?([0-9a-f]{6})$/i.exec(input.trim())
  return m ? `#${m[1].toUpperCase()}` : null
}

export function contrastRatio(a: string, b: string): number {
  return wcagContrast(a, b)
}

function pickOnAccent(accent: string): string {
  const light = '#FFFFFF'
  const dark = '#111111'
  const best = contrastRatio(light, accent) >= contrastRatio(dark, accent) ? light : dark
  // Mid-luminance colours can miss 4.5:1 with #111111; pure black always reaches it there.
  return contrastRatio(best, accent) >= MIN_CONTRAST ? best : '#000000'
}

function deriveInk(accent: string, mode: Mode): string {
  const surface = SURFACE[mode]
  const base = oklch(parse(accent))
  if (!base) return mode === 'light' ? '#111111' : '#FFFFFF'
  const step = mode === 'light' ? -0.02 : 0.02
  let color = { ...base }
  for (let i = 0; i < 60; i++) {
    const hex = formatHex(color)
    if (contrastRatio(hex, surface) >= MIN_CONTRAST) return hex.toUpperCase()
    color = { ...color, l: Math.min(1, Math.max(0, (color.l ?? 0) + step)) }
  }
  return mode === 'light' ? '#111111' : '#FFFFFF'
}

/** Neutral ink, or ochre when the accent is itself a grey. Same rule in src-tauri/src/pdf/base.typ. */
function deriveOut(accent: string, mode: Mode): string {
  if ((oklch(parse(accent))?.c ?? 0) > 0.04) return mode === 'light' ? '#3F3F46' : '#D4D4D8'
  return mode === 'light' ? '#B7791F' : '#D9A441'
}

export function deriveAccent(hex: string, mode: Mode): AccentTokens {
  const accent = normalizeHex(hex) ?? DEFAULT_ACCENT
  const alpha = mode === 'light' ? '1F' : '2E' // 12% / 18%
  return {
    accent,
    onAccent: pickOnAccent(accent),
    accentInk: deriveInk(accent, mode),
    accentSoft: `${accent}${alpha}`,
    out: deriveOut(accent, mode),
  }
}
