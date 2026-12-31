// Money display and input. Amounts are always integer millimes (1 unit = 1000) — never floats.

const NNBSP = '\u202F' // narrow no-break space, French thousands separator
const UNIT = 1000

export interface MoneyFormat {
  decimals?: number
  label?: string
  locale?: 'fr' | 'en'
}

export function formatMoney(millimes: number, { decimals = 3, label = 'DT', locale = 'fr' }: MoneyFormat = {}): string {
  const [group, point] = locale === 'en' ? [',', '.'] : [NNBSP, ',']
  const sign = millimes < 0 ? '-' : ''
  const abs = Math.abs(Math.trunc(millimes))
  const whole = String(Math.floor(abs / UNIT)).replace(/\B(?=(\d{3})+(?!\d))/g, group)
  let out = sign + whole
  if (decimals > 0)
    out +=
      point +
      String(abs % UNIT)
        .padStart(3, '0')
        .slice(0, decimals)
        .padEnd(decimals, '0')
  return label ? `${out} ${label}` : out
}

/**
 * Parses what a person types into millimes: "1 300,5", "1300.5", "1,300.5", "1.300,5", "1 300 DT".
 * When both separators appear, the last one is the decimal point. Null if invalid.
 */
export function parseMoney(input: string): number | null {
  let s = input.replace(/[\s\u00A0\u202F]/g, '').replace(/(dt|tnd|eur|€)$/i, '')
  const lastComma = s.lastIndexOf(',')
  const lastDot = s.lastIndexOf('.')
  if (lastComma >= 0 && lastDot >= 0) {
    s = lastComma > lastDot ? s.replaceAll('.', '').replace(',', '.') : s.replaceAll(',', '')
  } else {
    s = s.replace(',', '.')
  }
  if (!/^\d+(\.\d{1,3})?$/.test(s)) return null
  const [whole, frac = ''] = s.split('.')
  return Number(whole) * UNIT + Number(frac.padEnd(3, '0'))
}

const DATE_LOCALES = { fr: 'fr-FR', en: 'en-GB' } as const

/** `2026-02-03` → `03/02/2026` (day first in both languages, as used locally). Non-dates pass through. */
export function formatDate(iso: string, locale: 'fr' | 'en' = 'fr'): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso)
  if (!m) return iso
  const date = new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]))
  return new Intl.DateTimeFormat(DATE_LOCALES[locale], { day: '2-digit', month: '2-digit', year: 'numeric' }).format(date)
}

/** What a person types as a date, day first: `31/12/2026`, `31-12-26`, `31122026` → `2026-12-31`. Null if invalid. */
export function parseDate(input: string): string | null {
  const s = input.trim()
  const m = /^(\d{1,2})[/.\- ](\d{1,2})[/.\- ](\d{4}|\d{2})$/.exec(s) ?? /^(\d{2})(\d{2})(\d{4})$/.exec(s)
  if (!m) return null
  const [day, month] = [Number(m[1]), Number(m[2])]
  const year = Number(m[3]) + (m[3].length === 2 ? 2000 : 0)
  const date = new Date(year, month - 1, day)
  return date.getMonth() === month - 1 && date.getDate() === day ? todayIso(date) : null
}

/** Today's date as `YYYY-MM-DD` in local time (not UTC, which can be yesterday late at night). */
export function todayIso(now: Date = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`
}

/** Month to start from in a fiscal year: the current one, or January when the year has not begun. */
export function firstMonth(year: number, now: Date = new Date()): number {
  return year > now.getFullYear() ? 1 : now.getMonth() + 1
}

/** Name of a month, 1–12: `mars`, or `févr` when short. */
export function monthName(month: number, locale: 'fr' | 'en' = 'fr', style: 'long' | 'short' = 'long'): string {
  return new Intl.DateTimeFormat(DATE_LOCALES[locale], { month: style }).format(new Date(2000, month - 1, 1)).replace('.', '')
}
