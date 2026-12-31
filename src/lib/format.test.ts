import { describe, expect, it } from 'vitest'
import { firstMonth, formatDate, formatMoney, parseDate, parseMoney, todayIso } from './format'

const NNBSP = '\u202F'

describe('formatMoney', () => {
  it('formats DT with 3 decimals by default', () => expect(formatMoney(1_300_000)).toBe(`1${NNBSP}300,000 DT`))
  it('formats zero', () => expect(formatMoney(0)).toBe('0,000 DT'))
  it('formats with no decimals', () => expect(formatMoney(1_300_000, { decimals: 0 })).toBe(`1${NNBSP}300 DT`))
  it('formats EUR with 2 decimals', () => expect(formatMoney(1_300_000, { decimals: 2, label: 'EUR' })).toBe(`1${NNBSP}300,00 EUR`))
  it('formats millions and negatives', () => expect(formatMoney(-1_234_567_890)).toBe(`-1${NNBSP}234${NNBSP}567,890 DT`))
  it('omits the label when empty', () => expect(formatMoney(80_000, { label: '' })).toBe('80,000'))
  it('formats in English style', () => expect(formatMoney(1_300_500, { locale: 'en' })).toBe('1,300.500 DT'))
})

describe('parseMoney', () => {
  it('accepts a comma decimal with spaces', () => expect(parseMoney('1 300,5')).toBe(1_300_500))
  it('accepts a dot decimal', () => expect(parseMoney('1300.5')).toBe(1_300_500))
  it('accepts an integer', () => expect(parseMoney('1300')).toBe(1_300_000))
  it('accepts narrow no-break spaces and a DT suffix', () => expect(parseMoney(`1${NNBSP}300 DT`)).toBe(1_300_000))
  it('keeps three decimals exactly', () => expect(parseMoney('0,125')).toBe(125))
  it('rejects more than three decimals', () => expect(parseMoney('1,0001')).toBeNull())
  it('rejects text', () => expect(parseMoney('abc')).toBeNull())
  it('rejects negatives', () => expect(parseMoney('-5')).toBeNull())
  it('rejects empty input', () => expect(parseMoney('  ')).toBeNull())
  it('accepts English thousands separators', () => expect(parseMoney('1,300.5')).toBe(1_300_500))
  it('accepts French thousands with dots', () => expect(parseMoney('1.300,5')).toBe(1_300_500))
})

describe('formatDate', () => {
  it('formats French dates', () => expect(formatDate('2026-02-03', 'fr')).toBe('03/02/2026'))
  it('formats English dates day-first', () => expect(formatDate('2026-02-03', 'en')).toBe('03/02/2026'))
  it('returns the input when it is not a date', () => expect(formatDate('n/a', 'fr')).toBe('n/a'))
})

describe('parseDate', () => {
  it('reads the day first', () => expect(parseDate('05/02/2026')).toBe('2026-02-05'))
  it('accepts short forms and other separators', () => {
    expect(parseDate('5/2/26')).toBe('2026-02-05')
    expect(parseDate(' 31-12-2026 ')).toBe('2026-12-31')
    expect(parseDate('31.12.2026')).toBe('2026-12-31')
    expect(parseDate('31122026')).toBe('2026-12-31')
  })
  it('rejects days that do not exist', () => {
    expect(parseDate('31/02/2026')).toBeNull()
    expect(parseDate('12/31/2026')).toBeNull()
    expect(parseDate('00/01/2026')).toBeNull()
  })
  it('rejects an unfinished date', () => expect(parseDate('31/12/')).toBeNull())
})

describe('firstMonth', () => {
  const december = new Date(2026, 11, 31)
  it('is the current month in the current year', () => expect(firstMonth(2026, december)).toBe(12))
  it('is January in a year that has not begun', () => expect(firstMonth(2027, december)).toBe(1))
})

describe('todayIso', () => {
  it('returns YYYY-MM-DD in local time', () => expect(todayIso(new Date(2026, 0, 5, 23, 30))).toBe('2026-01-05'))
})
