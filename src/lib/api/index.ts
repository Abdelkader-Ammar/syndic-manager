// Typed wrappers over Tauri commands (src-tauri/src/commands). Keep names in sync with Rust.
// Money values are integer millimes.
import { invoke } from '@tauri-apps/api/core'
import { tMessage } from '../i18n/index.svelte'

export type Settings = Record<string, string>

export interface AppInfo {
  version: string
  data_dir: string
  test: boolean
}

export interface Category {
  id: number
  name: string
  color: string
  sortOrder: number
  fee: number | null
  unitCount: number
  /** Units shown block by block (Bloc A, Bloc B…). */
  groupByBlock: boolean
}

export interface Owner {
  id: number
  fullName: string
  phone: string | null
  email: string | null
  unitCount: number
}

export interface OwnerInput {
  fullName: string
  phone: string | null
  email: string | null
}

export interface Unit {
  id: number
  code: string
  block: string
  categoryId: number
  categoryName: string
  categoryColor: string
  ownerId: number | null
  ownerName: string | null
  active: boolean
}

export interface UnitInput {
  code: string
  block: string
  categoryId: number
  ownerId: number | null
  active: boolean
}

export interface PasteRow {
  line: number
  code: string
  owner: string
  category: string
}

export interface PasteResult {
  rows: PasteRow[]
  errors: { line: number; message: string }[]
}

export interface ImportSummary {
  unitsCreated: number
  unitsUpdated: number
  ownersCreated: number
  categoriesCreated: number
}

export interface FiscalYear {
  year: number
  /** Money in the bank on 1 January, null while unknown. */
  opening: number | null
  closed: boolean
  /** Payments recorded in the year (voided included) and the total of the valid ones. */
  payments: number
  total: number
}

export interface YearTotal {
  year: number
  count: number
  total: number
}

export interface LegacyReport {
  communityName: string
  unitCount: number
  owners: { name: string; units: string[] }[]
  categories: { name: string; color: string; unitCount: number; proposedFee: number | null }[]
  /** Payments grouped by the year of their date. */
  datesByYear: YearTotal[]
  /** Fiscal year each group goes to unless changed (advance payments count in the main year). */
  proposedYear: number
  legacyTotal: number
  excludedTotal: number
  warnings: string[]
  blocking: string | null
}

/** Fiscal year chosen for the payments dated in `dateYear`. */
export interface YearChoice {
  dateYear: number
  fiscalYear: number
}

export interface FeeChoice {
  category: string
  year: number
  amount: number
}

export interface ImportResult {
  units: number
  owners: number
  categories: number
  payments: number
  years: YearTotal[]
}

export type Status = 'exempt' | 'unpaid' | 'partial' | 'paid'

export interface UnitBalance {
  unitId: number
  code: string
  block: string
  categoryId: number
  categoryName: string
  categoryColor: string
  groupByBlock: boolean
  ownerId: number | null
  ownerName: string | null
  active: boolean
  due: number
  paid: number
  remaining: number
  surplus: number
  status: Status
  arrears: number
  lastPaidOn: string | null
}

export interface OwnerSummary {
  ownerId: number
  fullName: string
  units: string[]
  due: number
  paid: number
  remaining: number
  status: Status
  arrears: number
}

export interface YearSummary {
  year: number
  due: number
  collected: number
  outstanding: number
  arrears: number
  spent: number
  /** Money in the bank on 1 January and at the end of the year (or now), null while unknown. */
  opening: number | null
  balance: number | null
  unitsPaid: number
  unitsPartial: number
  unitsUnpaid: number
  unitsExempt: number
}

export interface CategoryProgress {
  id: number
  name: string
  color: string
  units: number
  due: number
  collected: number
  remaining: number
  unpaid: number
}

/** A payment or an expense. */
export interface Movement {
  incoming: boolean
  /** Payer, or type of expense. */
  label: string | null
  /** Unit code, or note of the expense. */
  detail: string | null
  amount: number
  date: string
}

export interface FollowUp {
  unitId: number
  code: string
  ownerName: string | null
  remaining: number
  arrears: number
}

export interface Overview {
  summary: YearSummary
  /** Collected per calendar month, January first. */
  monthly: number[]
  spentMonthly: number[]
  categories: CategoryProgress[]
  expenseTypes: TypeTotal[]
  recent: Movement[]
  /** Expected expenses not recorded yet, up to this month. */
  toPay: ToPay[]
  toFollow: FollowUp[]
  toFollowCount: number
}

/** Sharing with other PCs through an online copy. */
export interface SyncStatus {
  shared: boolean
  host: string
  deviceName: string
  /** ISO 8601, UTC. */
  syncedAt: string | null
}

/** A copy of the database the app made by itself (before an upgrade, import or restore). */
export interface SavedCopy {
  path: string
  name: string
  kind: 'upgrade' | 'import' | 'restore' | 'delete' | 'share'
  /** Unix seconds. */
  created: number
  size: number
}

/** A printable document: a payment receipt, or one of the reports of a year. */
export type DocRef = { kind: 'receipt'; id: number } | { kind: 'report' | 'expenseReport' | 'summary'; year: number }

export interface RenderedDoc {
  /** PDF, base64. */
  data: string
  fileName: string
}

export interface Payment {
  id: number
  unitId: number
  unitCode: string
  fiscalYear: number
  amount: number
  paidOn: string
  method: string
  reference: string | null
  note: string | null
  payerName: string | null
  receiptNo: string
  voided: boolean
  voidReason: string | null
  createdAt: string
  /** PC the payment was recorded on, in a shared residence. */
  recordedBy: string | null
}

export interface PaymentInput {
  unitId: number
  fiscalYear: number
  amount: number
  paidOn: string
  method: string
  reference: string | null
  note: string | null
  payerName: string | null
}

export interface HistoryCell {
  year: number
  due: number
  paid: number
  status: Status
  dates: string[]
}

export interface History {
  years: number[]
  rows: {
    unitId: number
    code: string
    block: string
    ownerName: string | null
    categoryName: string
    categoryColor: string
    groupByBlock: boolean
    cells: HistoryCell[]
  }[]
}

export interface HistoryReport {
  communityName: string
  proposedYear: number
  datesByYear: YearTotal[]
  payments: number
  total: number
  duplicates: string[]
  renumbered: string[]
  unitsMatched: number
  unitsNew: string[]
  categories: LegacyReport['categories']
  categoriesNew: string[]
  ownerChanges: { code: string; inFile: string; current: string | null }[]
  legacyTotal: number
  excludedTotal: number
  warnings: string[]
}

export interface HistoryResult {
  year: number
  unitsCreated: number
  ownersCreated: number
  categoriesCreated: number
  payments: number
  duplicates: number
  renumbered: number
  total: number
}

export type ExpenseKind = 'salary' | 'bill' | 'other'

export interface ExpenseTypeInput {
  name: string
  kind: ExpenseKind
  color: string
  /** Months between two payments, 0 = occasional. */
  every: number
  /** Usual amount, proposed when paying. */
  amount: number | null
  /** First month a payment is expected, YYYY-MM. */
  startsOn: string
  active: boolean
}

export interface ExpenseType extends ExpenseTypeInput {
  id: number
  used: number
}

export interface ExpenseInput {
  typeId: number
  fiscalYear: number
  /** Month the expense is for, 1–12. */
  month: number
  amount: number
  paidOn: string
  method: string
  reference: string | null
  note: string | null
}

export interface Expense extends ExpenseInput {
  id: number
  typeName: string
  color: string
  recordedBy: string | null
  /** A bill unusually high next to the ones before. */
  high: boolean
}

/** An expected expense not recorded yet. */
export interface ToPay {
  typeId: number
  name: string
  color: string
  month: number
  amount: number | null
  method: string | null
  /** The month has come. */
  due: boolean
}

export interface TypeTotal {
  name: string
  color: string
  total: number
}

export interface BillHistory {
  typeId: number
  name: string
  color: string
  /** Oldest first. */
  bills: { year: number; month: number; amount: number; high: boolean }[]
}

export interface YearExpenses {
  total: number
  average: number
  monthly: number[]
  byType: TypeTotal[]
  toPay: ToPay[]
  expenses: Expense[]
  bills: BillHistory[]
}

/** Balance of the bank account at the end of a day. */
export interface BankReading {
  date: string
  amount: number
}

export const PAYMENT_METHODS = ['Espèces', 'Virement', 'Versement', 'Chèque'] as const

export const api = {
  getSettings: () => invoke<Settings>('get_settings'),
  updateSettings: (values: Settings) => invoke<Settings>('update_settings', { values }),
  listYears: () => invoke<number[]>('list_years'),
  appInfo: () => invoke<AppInfo>('app_info'),

  listCategories: (year: number) => invoke<Category[]>('list_categories', { year }),
  createCategory: (name: string, color: string) => invoke<number>('create_category', { name, color }),
  updateCategory: (id: number, name: string, color: string) => invoke<void>('update_category', { id, name, color }),
  setCategoryGrouping: (id: number, on: boolean) => invoke<void>('set_category_grouping', { id, on }),
  deleteCategory: (id: number) => invoke<void>('delete_category', { id }),
  setCategoryFee: (year: number, categoryId: number, amount: number) => invoke<void>('set_category_fee', { year, categoryId, amount }),

  listOwners: () => invoke<Owner[]>('list_owners'),
  createOwner: (input: OwnerInput) => invoke<number>('create_owner', { input }),
  ensureOwner: (name: string) => invoke<number>('ensure_owner', { name }),
  updateOwner: (id: number, input: OwnerInput) => invoke<void>('update_owner', { id, input }),
  deleteOwner: (id: number) => invoke<void>('delete_owner', { id }),

  listUnits: () => invoke<Unit[]>('list_units'),
  createUnit: (input: UnitInput) => invoke<number>('create_unit', { input }),
  updateUnit: (id: number, input: UnitInput) => invoke<void>('update_unit', { id, input }),
  deleteUnit: (id: number) => invoke<void>('delete_unit', { id }),
  previewPaste: (text: string) => invoke<PasteResult>('preview_paste', { text }),
  importPaste: (text: string) => invoke<ImportSummary>('import_paste', { text }),

  listFiscalYears: () => invoke<FiscalYear[]>('list_fiscal_years'),
  openNextYear: () => invoke<number>('open_next_year'),
  deleteFiscalYear: (year: number) => invoke<number>('delete_fiscal_year', { year }),
  completeSetup: () => invoke<Settings>('complete_setup'),

  getLogo: () => invoke<string | null>('get_logo'),
  setLogo: (dataUrl: string) => invoke<void>('set_logo', { dataUrl }),
  clearLogo: () => invoke<void>('clear_logo'),

  inspectLegacy: (path: string) => invoke<LegacyReport>('inspect_legacy', { path }),
  applyLegacy: (path: string, fees: FeeChoice[], years: YearChoice[]) => invoke<ImportResult>('apply_legacy', { path, fees, years }),
  inspectHistory: (path: string) => invoke<HistoryReport>('inspect_history', { path }),
  applyHistory: (path: string, year: number, fees: FeeChoice[]) => invoke<HistoryResult>('apply_history', { path, year, fees }),

  createPayment: (input: PaymentInput) => invoke<Payment>('create_payment', { input }),
  updatePayment: (id: number, input: PaymentInput) => invoke<Payment>('update_payment', { id, input }),
  voidPayment: (id: number, reason: string) => invoke<Payment>('void_payment', { id, reason }),
  listPayments: (year: number) => invoke<Payment[]>('list_payments', { year }),
  listUnitPayments: (unitId: number) => invoke<Payment[]>('list_unit_payments', { unitId }),
  unitBalances: (year: number) => invoke<UnitBalance[]>('unit_balances', { year }),
  ownerSummaries: (year: number) => invoke<OwnerSummary[]>('owner_summaries', { year }),
  yearOverview: (year: number) => invoke<Overview>('year_overview', { year }),

  listExpenseTypes: () => invoke<ExpenseType[]>('list_expense_types'),
  createExpenseTypes: (inputs: ExpenseTypeInput[]) => invoke<void>('create_expense_types', { inputs }),
  updateExpenseType: (id: number, input: ExpenseTypeInput) => invoke<void>('update_expense_type', { id, input }),
  reorderExpenseTypes: (ids: number[]) => invoke<void>('reorder_expense_types', { ids }),
  deleteExpenseType: (id: number) => invoke<void>('delete_expense_type', { id }),
  createExpense: (input: ExpenseInput) => invoke<number>('create_expense', { input }),
  updateExpense: (id: number, input: ExpenseInput) => invoke<void>('update_expense', { id, input }),
  deleteExpense: (id: number) => invoke<void>('delete_expense', { id }),
  yearExpenses: (year: number) => invoke<YearExpenses>('year_expenses', { year }),
  listBankReadings: () => invoke<BankReading[]>('list_bank_readings'),
  setBankReading: (date: string, amount: number) => invoke<void>('set_bank_reading', { date, amount }),
  deleteBankReading: (date: string) => invoke<void>('delete_bank_reading', { date }),

  createBackup: (path: string) => invoke<string>('create_backup', { path }),
  listBackups: () => invoke<SavedCopy[]>('list_backups'),
  restoreBackup: (path: string) => invoke<string>('restore_backup', { path }),
  receiptPreview: (prefix: string, year: number) => invoke<string>('receipt_preview', { prefix, year }),
  renderDocument: (doc: DocRef) => invoke<RenderedDoc>('render_document', { doc }),
  suggestSavePath: (fileName: string) => invoke<string>('suggest_save_path', { fileName }),
  saveDocument: (doc: DocRef, path: string) => invoke<string>('save_document', { doc, path }),
  revealInFolder: (path: string) => invoke<void>('reveal_in_folder', { path }),
  paymentHistory: () => invoke<History>('payment_history'),
  openPreviousYear: () => invoke<number>('open_previous_year'),

  syncStatus: () => invoke<SyncStatus>('sync_status'),
  syncShare: (address: string, key: string, device: string) => invoke<SyncStatus>('sync_share', { address, key, device }),
  syncJoin: (code: string, device: string) => invoke<SyncStatus>('sync_join', { code, device }),
  syncNow: () => invoke<{ changed: boolean; status: SyncStatus }>('sync_now'),
  syncInvite: () => invoke<string>('sync_invite'),
  syncLeave: () => invoke<SyncStatus>('sync_leave'),

  windowTheme: (theme: string, dark: boolean) => invoke<void>('window_theme', { theme, dark }),
}

/** Tauri rejects with the AppError message key; translate it, or show anything else as text. */
export function errorText(e: unknown): string {
  const raw = typeof e === 'string' ? e : e instanceof Error ? e.message : String(e)
  return tMessage(raw)
}
