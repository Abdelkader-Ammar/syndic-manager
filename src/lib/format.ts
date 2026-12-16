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
  if (decimals > 0) out += point + String(abs % UNIT).padStart(3, '0').slice(0, decimals).padEnd(decimals, '0')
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
