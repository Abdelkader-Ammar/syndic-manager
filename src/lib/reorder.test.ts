import { describe, expect, it } from 'vitest'
import { dropIndex, moved } from './reorder'

describe('moved', () => {
  it('takes an item down or up', () => {
    expect(moved(['a', 'b', 'c', 'd'], 0, 2)).toEqual(['b', 'c', 'a', 'd'])
    expect(moved(['a', 'b', 'c', 'd'], 3, 1)).toEqual(['a', 'd', 'b', 'c'])
  })
  it('leaves the original list as it was', () => {
    const list = [1, 2]
    moved(list, 0, 1)
    expect(list).toEqual([1, 2])
  })
})

describe('dropIndex', () => {
  const rows = [40, 40, 40, 40]
  it('stays until the middle of a neighbour', () => {
    expect(dropIndex(rows, 1, 60)).toBe(1)
    expect(dropIndex(rows, 1, 99)).toBe(1)
    expect(dropIndex(rows, 1, 101)).toBe(2)
    expect(dropIndex(rows, 1, 19)).toBe(0)
  })
  it('reaches both ends, even outside the list', () => {
    expect(dropIndex(rows, 2, -50)).toBe(0)
    expect(dropIndex(rows, 0, 900)).toBe(3)
  })
  it('does not swap back with a taller row', () => {
    // Row 0 goes past the middle of a row of 100: it must stay there at the same height.
    expect(dropIndex([40, 100], 0, 95)).toBe(1)
    expect(dropIndex([100, 40], 1, 95)).toBe(1)
  })
})
