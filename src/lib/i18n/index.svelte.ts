// Reactive translation layer. `t()` reads `i18n.locale`, so templates re-render on language change.
import { interpolate, parseMessage, resolveLocale, type Locale, type Params } from './core'
import { en } from './en'
import { fr, type Key } from './fr'

export type { Key, Locale }

const DICTS: Record<Locale, Record<Key, string>> = { fr, en }

class I18n {
  locale = $state<Locale>('fr')
}

export const i18n = new I18n()

/** Applies the `language` setting ('' = follow Windows). */
export function setLocale(setting: string | undefined) {
  i18n.locale = resolveLocale(setting, navigator.language)
  document.documentElement.lang = i18n.locale
}

export function t(key: Key, params?: Params): string {
  return interpolate(DICTS[i18n.locale][key], params)
}

/** Plural helper: uses `<base>_one` for 1 and `<base>_other` otherwise, with `{n}`. */
export function tn(base: string, n: number, params: Params = {}): string {
  const key = `${base}_${n === 1 ? 'one' : 'other'}` as Key
  return t(key, { n, ...params })
}

/**
 * Translates a message key coming from Rust (`unit.exists|code=V-1`) or returns free text as is.
 * `formatAmount` renders `amount` parameters (millimes) with the user's currency settings.
 */
export function tMessage(text: string, formatAmount?: (millimes: number) => string): string {
  const parsed = parseMessage(text)
  if (!parsed) return text
  const key = `err.${parsed.key}` as Key
  if (!(key in DICTS[i18n.locale])) return text
  const params: Params = { ...parsed.params }
  if (formatAmount && params.amount !== undefined && /^-?\d+$/.test(String(params.amount))) {
    params.amount = formatAmount(Number(params.amount))
  }
  return t(key, params)
}
