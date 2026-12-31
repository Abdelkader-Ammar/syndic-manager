// Putting the rows of a list in another order.

/** The list with the item at `from` taken to `to`. */
export function moved<T>(list: readonly T[], from: number, to: number): T[] {
  const out = [...list]
  out.splice(to, 0, ...out.splice(from, 1))
  return out
}

/**
 * Place of the row held at `from` when the pointer is at `y`, from the heights of the rows. It takes a
 * neighbour's place once past its middle, so rows of different heights do not swap back and forth.
 */
export function dropIndex(heights: number[], from: number, y: number): number {
  let top = 0
  let to = 0
  for (const [i, height] of heights.entries()) {
    const middle = top + height / 2
    if (i < from ? y >= middle : i > from && y > middle) to++
    top += height
  }
  return to
}
