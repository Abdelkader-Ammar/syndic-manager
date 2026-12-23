import { describe, expect, it } from 'vitest'
import { LIGHTING, lights, shareOf, WINDOWS, windows } from './residence'

const count = (paid: number, partial: number, unpaid: number) => {
  const l = lights(paid, partial, unpaid)
  return [l.filter((x) => x === 'full').length, l.filter((x) => x === 'half').length, l.filter((x) => x === 'off').length]
}

describe('residence drawing', () => {
  it('lights every window once', () => {
    expect(windows).toHaveLength(WINDOWS)
    expect([...LIGHTING].sort((a, b) => a - b)).toEqual(windows.map((_, i) => i))
  })

  it('shows the same share whatever the size of the residence', () => {
    expect(count(12, 6, 6)).toEqual([12, 6, 6])
    expect(count(150, 75, 75)).toEqual([12, 6, 6])
  })

  it('is fully lit only when everyone has paid, and dark only when nobody has', () => {
    expect(count(300, 0, 0)).toEqual([24, 0, 0])
    expect(count(299, 0, 1)).toEqual([23, 0, 1])
    expect(count(299, 1, 0)).toEqual([23, 1, 0])
    expect(count(1, 0, 299)).toEqual([1, 0, 23])
    expect(count(0, 0, 300)).toEqual([0, 0, 24])
    expect(count(0, 0, 0)).toEqual([0, 0, 24])
  })

  it('never rounds the percentage up to 100', () => {
    expect(shareOf(299, 300, 100)).toBe(99)
    expect(shareOf(300, 300, 100)).toBe(100)
    expect(shareOf(1, 300, 100)).toBe(1)
  })
})
