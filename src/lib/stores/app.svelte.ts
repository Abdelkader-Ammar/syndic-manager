import { getCurrentWebview } from '@tauri-apps/api/webview'
import { relaunch } from '@tauri-apps/plugin-process'
import { check, type Update } from '@tauri-apps/plugin-updater'
import { api, errorText, type AppInfo, type DocRef, type Expense, type Payment, type Settings, type SyncStatus } from '../api'
import { firstMonth, formatMoney } from '../format'
import { i18n, setLocale, t } from '../i18n/index.svelte'
import { applyTheme, watchSystemTheme } from '../theme/theme'

export type IncomeView = 'plan' | 'owners' | 'journal' | 'history'
export type Page = 'apercu' | 'recettes' | 'depenses' | 'parametres'
export type SettingsSection =
  'communaute' | 'categories' | 'logements' | 'depenses' | 'exercices' | 'documents' | 'affichage' | 'donnees' | 'apropos'

export interface Toast {
  id: number
  text: string
  tone: 'neutral' | 'error'
}

export type UpdateState = 'idle' | 'checking' | 'none' | 'available' | 'installing' | 'error'

export type SyncState = 'ok' | 'syncing' | 'offline' | 'error'

const SYNC_EVERY = 45_000

export const ZOOM_STEPS = [0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2]
export const SIDEBAR = { min: 200, max: 360, default: 248, collapsed: 64 }

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v))

class AppStore {
  page = $state<Page>('apercu')
  settingsSection = $state<SettingsSection>('communaute')
  private shownYear = $state<number>(new Date().getFullYear())
  years = $state<number[]>([])
  settings = $state<Settings>({})
  info = $state<AppInfo | null>(null)
  ready = $state(false)
  fatal = $state<string | null>(null)
  toasts = $state<Toast[]>([])
  logo = $state<string | null>(null)
  /** Bumped after any change to units, payments, expenses or the bank balance; pages reload what they show. */
  dataVersion = $state(0)
  /** Number of units, so actions that need one (new payment) can be disabled. */
  unitCount = $state(0)
  /** Last Recettes view, so links from other pages can open a given one. */
  incomeView = $state<IncomeView>('plan')
  /** Document shown in the preview dialog. */
  documentRequest = $state<{ doc: DocRef; title: string } | null>(null)
  /** Open request for the payment dialog (new payment, optionally for a unit, or edit). */
  paymentRequest = $state<{ unitId: number | null; payment: Payment | null } | null>(null)
  /** Open request for the expense dialog (new, or edit). */
  expenseRequest = $state<{ expense: Expense | null } | null>(null)
  /** Month shown in Dépenses, 1–12. */
  expenseMonth = $state(new Date().getMonth() + 1)
  bankOpen = $state(false)
  /** Set by a page with unsaved edits: navigation then asks before leaving. */
  leaveGuard = $state(false)
  pendingLeave = $state<(() => void) | null>(null)
  /** True while the setup wizard is open, so saving settings mid-wizard does not close it. */
  wizardActive = $state(false)

  zoom = $state(1)
  sidebarWidth = $state(SIDEBAR.default)
  sidebarCollapsed = $state(false)
  /** Viewport (in CSS px, so it follows zoom) too narrow for an expanded sidebar. */
  narrow = $state(false)
  private nextToast = 1

  /** Fiscal year on screen. */
  get year() {
    return this.shownYear
  }

  /** The month shown in Dépenses follows when going to or from a year that has not begun: December 2027 means nothing in 2026. */
  set year(year: number) {
    const now = new Date().getFullYear()
    if (year !== this.shownYear && (year > now || this.shownYear > now)) this.expenseMonth = firstMonth(year)
    this.shownYear = year
  }

  private persistTimer: ReturnType<typeof setTimeout> | undefined
  private pending: Settings = {}

  // ---- updates (signed installers from the latest GitHub release)
  updateState = $state<UpdateState>('idle')
  updateInfo = $state<{ version: string; notes: string } | null>(null)
  updateProgress = $state(0)
  updateDismissed = $state(false)
  private pendingUpdate: Update | null = null

  /** Looks for a newer release. Silent on failure unless the person asked (no network, etc.). */
  async checkForUpdate(manual = false) {
    // An update would install the real app from a test version.
    if (this.info?.test) return
    if (this.updateState === 'checking' || this.updateState === 'installing') return
    this.updateState = 'checking'
    try {
      const update = await check()
      this.pendingUpdate = update
      if (update) {
        this.updateInfo = { version: update.version, notes: update.body ?? '' }
        this.updateState = 'available'
        if (manual) this.updateDismissed = false
      } else {
        this.updateState = 'none'
      }
    } catch (e) {
      this.updateState = manual ? 'error' : 'idle'
      if (manual) this.toast(errorText(e), 'error')
    }
  }

  /** Downloads, verifies the signature, installs and restarts on the new version. */
  async installUpdate() {
    const update = this.pendingUpdate
    if (!update) return
    this.updateState = 'installing'
    this.updateProgress = 0
    let total = 0
    let received = 0
    try {
      await update.downloadAndInstall((event) => {
        if (event.event === 'Started') total = event.data.contentLength ?? 0
        else if (event.event === 'Progress') {
          received += event.data.chunkLength
          this.updateProgress = total ? Math.min(1, received / total) : 0
        }
      })
      await relaunch()
    } catch (e) {
      this.updateState = 'available'
      this.toast(errorText(e), 'error')
    }
  }

  // ---- shared residence: fetch what the other PCs saved, now and then and when the window is back
  sync = $state<SyncStatus | null>(null)
  syncState = $state<SyncState>('ok')
  syncError = $state<string | null>(null)
  /** Bumped when data from another PC arrived, for the settings pages. */
  syncVersion = $state(0)
  private syncTimer: ReturnType<typeof setInterval> | undefined
  private syncRun: Promise<void> | null = null

  /** Starts syncing if this residence is shared. Safe to call again. */
  async startSync() {
    this.sync = await api.syncStatus()
    if (!this.sync.shared) return
    if (!this.syncTimer) {
      this.syncTimer = setInterval(() => this.syncNow(), SYNC_EVERY)
      window.addEventListener('focus', () => this.syncNow())
      window.addEventListener('online', () => this.syncNow())
    }
    await this.syncNow()
  }

  /** One sync at a time; callers during a run wait for that one. */
  syncNow(): Promise<void> {
    if (!this.sync?.shared) return Promise.resolve()
    this.syncRun ??= this.runSync().finally(() => (this.syncRun = null))
    return this.syncRun
  }

  private async runSync() {
    const before = this.syncState
    // Keep "offline" on screen while retrying, instead of flickering.
    if (before === 'ok') this.syncState = 'syncing'
    try {
      const { changed, status } = await api.syncNow()
      if (changed) {
        this.settings = await api.getSettings()
        applyTheme(this.settings)
        await this.refreshYears()
        if (!this.years.includes(this.year)) this.year = this.years[0] ?? this.year
        await this.refreshLogo()
        await this.changed()
        this.syncVersion++
      }
      this.sync = status
      this.syncState = 'ok'
      this.syncError = null
    } catch (e) {
      this.syncState = String(e).startsWith('sync.offline') ? 'offline' : 'error'
      this.syncError = errorText(e)
    }
  }

  get syncTime() {
    if (!this.sync?.syncedAt) return null
    const at = new Date(this.sync.syncedAt)
    const today = at.toDateString() === new Date().toDateString()
    return new Intl.DateTimeFormat(i18n.locale === 'fr' ? 'fr-FR' : 'en-GB', {
      ...(today ? {} : { day: '2-digit', month: '2-digit' }),
      hour: '2-digit',
      minute: '2-digit',
    }).format(at)
  }

  get syncLabel() {
    return t(`sync.state_${this.syncState}`)
  }

  async init() {
    try {
      const [settings, years, info, logo] = await Promise.all([api.getSettings(), api.listYears(), api.appInfo(), api.getLogo()])
      this.logo = logo
      this.unitCount = (await api.listUnits()).length
      this.settings = settings
      this.years = years
      this.info = info
      const current = new Date().getFullYear()
      this.year = years.includes(current) ? current : (years[0] ?? current)
      setLocale(settings.language)
      applyTheme(settings)
      watchSystemTheme(() => this.settings)
      this.sidebarWidth = clamp(Number(settings.sidebar_width) || SIDEBAR.default, SIDEBAR.min, SIDEBAR.max)
      this.sidebarCollapsed = settings.sidebar_collapsed === '1'
      await this.setZoom(Number(settings.ui_zoom) || 1, false)
      this.ready = true
      // Development only: VITE_START_PAGE=recettes:plan (or parametres:exercices…) opens a screen
      // directly, for screenshots without clicking through the app.
      if (import.meta.env.DEV && import.meta.env.VITE_START_PAGE) {
        const [page, sub] = String(import.meta.env.VITE_START_PAGE).split(':')
        if (page === 'recettes' && sub) this.incomeView = sub as IncomeView
        if (page === 'parametres' && sub) this.settingsSection = sub as SettingsSection
        this.page = page as Page
      }
      this.startSync().catch(() => {})
      // Development builds are never updated from GitHub.
      if (import.meta.env.PROD) setTimeout(() => this.checkForUpdate(), 4000)
    } catch (e) {
      this.fatal = errorText(e)
    }
  }

  get setupDone() {
    return this.settings.setup_done === '1'
  }

  get sidebarShownCollapsed() {
    return this.sidebarCollapsed || this.narrow
  }

  openDocument(doc: DocRef, title: string) {
    this.documentRequest = { doc, title }
  }

  /** Opens Recettes on a given view. */
  openIncome(view: IncomeView) {
    this.go(() => {
      this.incomeView = view
      this.page = 'recettes'
    })
  }

  /** Whole amounts without decimals (figures, charts); amounts with millimes keep them. */
  moneyShort(millimes: number, withLabel = true) {
    const decimals = millimes % 1000 === 0 ? 0 : Number(this.settings.currency_decimals ?? 3)
    return formatMoney(millimes, { decimals, label: withLabel ? (this.settings.currency_label ?? 'DT') : '', locale: i18n.locale })
  }

  /** Formats millimes with the community's currency settings and the interface language. */
  money(millimes: number, withLabel = true) {
    return formatMoney(millimes, {
      decimals: Number(this.settings.currency_decimals ?? 3),
      label: withLabel ? (this.settings.currency_label ?? 'DT') : '',
      locale: i18n.locale,
    })
  }

  private go(fn: () => void) {
    if (this.leaveGuard) this.pendingLeave = fn
    else fn()
  }

  navigate(page: Page) {
    this.go(() => (this.page = page))
  }

  openSection(section: SettingsSection) {
    this.go(() => (this.settingsSection = section))
  }

  /** Opens Paramètres on a given section. */
  openSettings(section: SettingsSection) {
    this.go(() => {
      this.settingsSection = section
      this.page = 'parametres'
    })
  }

  confirmLeave() {
    const fn = this.pendingLeave
    this.pendingLeave = null
    this.leaveGuard = false
    fn?.()
  }

  cancelLeave() {
    this.pendingLeave = null
  }

  /** Call after creating or changing units, payments, expenses or the bank balance. */
  async changed() {
    this.dataVersion++
    this.unitCount = (await api.listUnits()).length
  }

  recordPayment(unitId: number | null = null) {
    this.paymentRequest = { unitId, payment: null }
  }

  editPayment(payment: Payment) {
    this.paymentRequest = { unitId: payment.unitId, payment }
  }

  recordExpense() {
    this.expenseRequest = { expense: null }
  }

  editExpense(expense: Expense) {
    this.expenseRequest = { expense }
  }

  /** Opens Dépenses on a month. */
  openExpenses(month: number) {
    this.go(() => {
      this.expenseMonth = month
      this.page = 'depenses'
    })
  }

  async refreshYears() {
    this.years = await api.listYears()
  }

  async refreshLogo() {
    this.logo = await api.getLogo()
  }

  async completeSetup() {
    this.settings = await api.completeSetup()
  }

  async saveSettings(patch: Settings) {
    this.settings = await api.updateSettings(patch)
    applyTheme(this.settings)
    setLocale(this.settings.language)
  }

  async setLanguage(language: string) {
    setLocale(language)
    await this.saveSettings({ language })
  }

  /** Sets the webview zoom (snapped to 0.8–2) and remembers it. */
  async setZoom(level: number, persist = true) {
    const z = clamp(Math.round(level * 100) / 100, ZOOM_STEPS[0], ZOOM_STEPS.at(-1)!)
    this.zoom = z
    try {
      await getCurrentWebview().setZoom(z)
    } catch {
      // Not running inside Tauri (e.g. plain browser): ignore.
    }
    if (persist) this.persist({ ui_zoom: String(z) })
  }

  zoomStep(direction: 1 | -1) {
    const i = ZOOM_STEPS.findIndex((s) => s >= this.zoom - 0.001)
    const next = ZOOM_STEPS[clamp((i < 0 ? ZOOM_STEPS.length - 1 : i) + direction, 0, ZOOM_STEPS.length - 1)]
    return this.setZoom(next)
  }

  setSidebarWidth(px: number) {
    this.sidebarWidth = clamp(Math.round(px), SIDEBAR.min, SIDEBAR.max)
    this.persist({ sidebar_width: String(this.sidebarWidth) })
  }

  toggleSidebar(collapsed = !this.sidebarCollapsed) {
    this.sidebarCollapsed = collapsed
    this.persist({ sidebar_collapsed: collapsed ? '1' : '0' })
  }

  /** Debounced save for interface preferences that change continuously (drag, zoom). */
  private persist(patch: Settings) {
    Object.assign(this.settings, patch)
    Object.assign(this.pending, patch)
    clearTimeout(this.persistTimer)
    this.persistTimer = setTimeout(() => {
      const values = this.pending
      this.pending = {}
      api.updateSettings(values).catch(() => {})
    }, 400)
  }

  toast(text: string, tone: Toast['tone'] = 'neutral') {
    const id = this.nextToast++
    this.toasts.push({ id, text, tone })
    setTimeout(() => (this.toasts = this.toasts.filter((x) => x.id !== id)), 3200)
  }
}

export const app = new AppStore()
