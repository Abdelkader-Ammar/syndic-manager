import { api, type AppInfo, type Settings } from '../api'
import { formatMoney } from '../format'
import { applyTheme, watchSystemTheme } from '../theme/theme'

export type Page = 'apercu' | 'recettes' | 'depenses' | 'parametres'
export type SettingsSection = 'communaute' | 'categories' | 'logements' | 'exercices' | 'apropos'

export interface Toast {
  id: number
  text: string
  tone: 'neutral' | 'error'
}

class AppStore {
  page = $state<Page>('apercu')
  settingsSection = $state<SettingsSection>('communaute')
  year = $state<number>(new Date().getFullYear())
  years = $state<number[]>([])
  settings = $state<Settings>({})
  info = $state<AppInfo | null>(null)
  ready = $state(false)
  fatal = $state<string | null>(null)
  toasts = $state<Toast[]>([])
  logo = $state<string | null>(null)
  private nextToast = 1

  async init() {
    try {
      const [settings, years, info, logo] = await Promise.all([
        api.getSettings(),
        api.listYears(),
        api.appInfo(),
        api.getLogo(),
      ])
      this.logo = logo
      this.settings = settings
      this.years = years
      this.info = info
      const current = new Date().getFullYear()
      this.year = years.includes(current) ? current : (years[0] ?? current)
      applyTheme(settings)
      watchSystemTheme(() => this.settings)
      this.ready = true
    } catch (e) {
      this.fatal = String(e)
    }
  }

  get setupDone() {
    return this.settings.setup_done === '1'
  }

  /** Formats millimes with the community's currency settings. */
  money(millimes: number, withLabel = true) {
    return formatMoney(millimes, {
      decimals: Number(this.settings.currency_decimals ?? 3),
      label: withLabel ? (this.settings.currency_label ?? 'DT') : '',
    })
  }

  /** Opens Paramètres on a given section. */
  openSettings(section: SettingsSection) {
    this.settingsSection = section
    this.page = 'parametres'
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
  }

  toast(text: string, tone: Toast['tone'] = 'neutral') {
    const id = this.nextToast++
    this.toasts.push({ id, text, tone })
    setTimeout(() => (this.toasts = this.toasts.filter((t) => t.id !== id)), 3200)
  }
}

export const app = new AppStore()
