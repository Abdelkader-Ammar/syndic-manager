// The drawing on Aperçu: always the same white houses with arched windows, whose lights show the
// share of units that have paid. Not one window per unit.

/** Size of the drawing, and the line everything stands on. */
export const VIEW = { width: 700, height: 236, ground: 232 }

export interface House {
  x: number
  width: number
  height: number
  wall: 'near' | 'far'
}
export interface Arch {
  x: number
  /** Height of the sill above the ground. */
  sill: number
  width: number
  height: number
}

/** Back to front. */
export const houses: House[] = [
  { x: 228, width: 92, height: 178, wall: 'far' },
  { x: 412, width: 104, height: 196, wall: 'far' },
  { x: 34, width: 78, height: 84, wall: 'far' },
  { x: 98, width: 116, height: 126, wall: 'near' },
  { x: 300, width: 126, height: 112, wall: 'near' },
  { x: 500, width: 110, height: 138, wall: 'near' },
  { x: 596, width: 74, height: 78, wall: 'far' },
]

export const doors: Arch[] = [
  { x: 143, sill: 0, width: 26, height: 46 },
  { x: 248, sill: 0, width: 28, height: 48 },
  { x: 348, sill: 0, width: 26, height: 44 },
  { x: 539, sill: 0, width: 24, height: 46 },
]

/** Cypresses in front of the houses; the first one stands behind them. */
export const trees = [
  { x: 16, height: 92 },
  { x: 222, height: 74 },
  { x: 436, height: 66 },
  { x: 684, height: 104 },
]

const row = (sill: number, ...xs: number[]): Arch[] => xs.map((x) => ({ x, sill, width: 17, height: 29 }))
export const windows: Arch[] = [
  ...[48, 76].map((x) => ({ x, sill: 41, width: 15, height: 25 })),
  ...row(77, 114, 147, 180),
  ...row(25, 114, 180),
  ...row(129, 243, 275),
  ...row(79, 243, 275),
  ...row(63, 318, 352, 386),
  ...row(17, 318, 386),
  ...row(147, 432, 468),
  ...row(89, 516, 547, 578),
  ...row(35, 514, 572),
  ...row(31, 624),
]
export const WINDOWS = windows.length

/** Order in which the windows light up: scattered, like a real evening. */
export const LIGHTING = [10, 20, 21, 1, 13, 11, 2, 14, 16, 7, 22, 9, 19, 18, 4, 8, 17, 12, 6, 15, 23, 3, 0, 5]

export type Light = 'full' | 'half' | 'off'

/** `part` of `whole` on a scale of `size`: 0 and `size` only when it is really none or all. */
export function shareOf(part: number, whole: number, size: number): number {
  if (part <= 0 || whole <= 0) return 0
  if (part >= whole) return size
  return Math.min(size - 1, Math.max(1, Math.round((part / whole) * size)))
}

/** State of each window, by position in the drawing. */
export function lights(paid: number, partial: number, unpaid: number): Light[] {
  const total = paid + partial + unpaid
  const full = shareOf(paid, total, WINDOWS)
  const lit = Math.max(full, shareOf(paid + partial, total, WINDOWS))
  const out: Light[] = Array(WINDOWS).fill('off')
  LIGHTING.forEach((w, i) => {
    if (i < full) out[w] = 'full'
    else if (i < lit) out[w] = 'half'
  })
  return out
}

/** Outline of a round-topped opening whose top left corner is at (x, y). */
export function archPath(x: number, y: number, width: number, height: number): string {
  const r = width / 2
  return `M${x},${y + height}v${r - height}a${r},${r} 0 0 1 ${width},0v${height - r}z`
}

export function cypressPath(x: number, h: number): string {
  const drop = h - 8
  return `M${x},${VIEW.ground - h}c${h * 0.13},${h * 0.3} ${h * 0.16},${h * 0.62} ${h * 0.09},${drop}h${-h * 0.18}c${-h * 0.07},${-drop * 0.38} ${-h * 0.04},${-h * 0.66} ${h * 0.09},${-drop}z`
}
