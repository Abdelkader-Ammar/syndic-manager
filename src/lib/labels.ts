// Display labels for values stored in the database.
import type { ExpenseKind, Status } from './api'
import { t, type Key } from './i18n/index.svelte'

const METHOD_KEYS: Record<string, Key> = {
  Espèces: 'method.cash',
  Virement: 'method.transfer',
  Versement: 'method.deposit',
  Chèque: 'method.cheque',
}

/** Payment methods are stored in French; show them in the interface language. */
export function methodLabel(method: string): string {
  const key = METHOD_KEYS[method]
  return key ? t(key) : method
}

export function statusLabel(status: Status): string {
  return t(`status.${status}` as Key)
}

/** CSS colour variable for a status (always paired with a text label, never alone). */
export const STATUS_COLOR: Record<Status, string> = {
  paid: 'var(--pos)',
  partial: 'var(--warn)',
  unpaid: 'var(--neg)',
  exempt: 'var(--fg-3)',
}

/** Months between two payments offered for a type of expense, 0 = occasional. */
export const EVERY = [1, 2, 3, 4, 5, 6, 12, 0] as const

export function everyLabel(every: number): string {
  if (every === 0) return t('expense.every_0')
  if (every === 1) return t('expense.every_1')
  if (every === 12) return t('expense.every_12')
  return t('expense.every_n', { n: every })
}

export function kindLabel(kind: ExpenseKind): string {
  return t(`expense.kind_${kind}`)
}
