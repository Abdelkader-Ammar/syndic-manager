import { describe, expect, it } from 'vitest'
import { communityName, initials } from './text'

describe('initials', () => {
  it('skips French articles', () => expect(initials('Cité des Orangers')).toBe('CO'))
  it('uses two letters max', () => expect(initials('Résidence Les Jardins du Lac')).toBe('RJ'))
  it('handles one word', () => expect(initials('Andalous')).toBe('A'))
  it('handles elided article', () => expect(initials("Cité de l'Olivier")).toBe('CO'))
  it('falls back for blank names', () => expect(initials('   ')).toBe('MR'))
})

describe('communityName', () => {
  it('returns the configured name trimmed', () => expect(communityName({ community_name: ' Les Pins ' })).toBe('Les Pins'))
  it('falls back to a neutral label', () => expect(communityName({ community_name: '' })).toBe('Ma résidence'))
})
