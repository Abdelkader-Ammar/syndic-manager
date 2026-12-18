import { describe, expect, it } from 'vitest'
import { interpolate, parseMessage, resolveLocale } from './core'

describe('parseMessage', () => {
  it('splits key and params', () =>
    expect(parseMessage('paste.missing_category|line=3|code=V-2')).toEqual({
      key: 'paste.missing_category',
      params: { line: '3', code: 'V-2' },
    }))
  it('handles a bare key', () => expect(parseMessage('logo.too_large')).toEqual({ key: 'logo.too_large', params: {} }))
  it('restores look-alike characters', () => expect(parseMessage('category.exists|name=A¦b＝c')!.params).toEqual({ name: 'A|b=c' }))
  it('rejects free text', () => expect(parseMessage('Something went wrong: disk full')).toBeNull())
})

describe('interpolate', () => {
  it('replaces placeholders', () =>
    expect(interpolate('Le logement {code} existe déjà', { code: 'V-1' })).toBe('Le logement V-1 existe déjà'))
  it('leaves unknown placeholders visible', () => expect(interpolate('{a} et {b}', { a: 1 })).toBe('1 et {b}'))
})

describe('resolveLocale', () => {
  it('uses the explicit setting', () => expect(resolveLocale('en', 'fr-FR')).toBe('en'))
  it('follows Windows when unset', () => expect(resolveLocale('', 'en-US')).toBe('en'))
  it('defaults to French for other languages', () => expect(resolveLocale('', 'ar-TN')).toBe('fr'))
})
