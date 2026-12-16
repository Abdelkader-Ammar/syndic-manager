import { api, type AppInfo, type Settings } from '../api'
import { applyTheme, watchSystemTheme } from '../theme/theme'

export type Page = 'apercu' | 'recettes' | 'depenses' | 'parametres'

export interface Toast {
  id: number
  text: string
  tone: 'neutral' | 'error'
}

class AppStore {
  page = $state<Page>('apercu')
  year = $state<number>(new Date().getFullYear())
  years = $state<number[]>([])
  settings = $state<Settings>({})
  info = $state<AppInfo | null>(null)
  ready = $state(false)
  fatal = $state<string | null>(null)
  toasts = $state<Toast[]>([])
  private nextToast = 1

  async init() {
    try {
      const [settings, years, info] = await Promise.all([api.getSettings(), api.listYears(), api.appInfo()])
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
