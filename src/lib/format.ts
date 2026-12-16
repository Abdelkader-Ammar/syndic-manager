// Money display and input. Amounts are always integer millimes (1 unit = 1000) — never floats.

const NNBSP = '\u202F' // narrow no-break space, French thousands separator
const UNIT = 1000

export interface MoneyFormat {
  decimals?: number
  label?: string
}

function groupThousands(digits: string): string {
  return digits.replace(/\B(?=(\d{3})+(?!\d))/g, NNBSP)
}

export function formatMoney(millimes: number, { decimals = 3, label = 'DT' }: MoneyFormat = {}): string {
  const sign = millimes < 0 ? '-' : ''
  const abs = Math.abs(Math.trunc(millimes))
  const whole = Math.floor(abs / UNIT)
  const frac = abs % UNIT
  let out = sign + groupThousands(String(whole))
  if (decimals > 0) {
    const fracText = String(frac).padStart(3, '0').slice(0, decimals).padEnd(decimals, '0')
    out += ',' + fracText
  }
  return label ? `${out} ${label}` : out
}

/** Parses what a person types ("1 300,5", "1300.5", "1 300 DT") into millimes. Null if invalid. */
export function parseMoney(input: string): number | null {
  const cleaned = input
    .replace(/[\s\u00A0\u202F]/g, '')
    .replace(/(dt|tnd|eur|€)$/i, '')
    .replace(',', '.')
  if (!/^\d+(\.\d{1,3})?$/.test(cleaned)) return null
  const [whole, frac = ''] = cleaned.split('.')
  return Number(whole) * UNIT + Number(frac.padEnd(3, '0'))
}
