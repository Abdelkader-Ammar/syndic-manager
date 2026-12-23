import { api } from '../api'
import { deriveAccent, type Mode } from './accent'

export type ThemePref = 'light' | 'dark' | 'system'

const systemDark = () => window.matchMedia('(prefers-color-scheme: dark)').matches

export function resolveMode(pref: string): Mode {
  if (pref === 'light' || pref === 'dark') return pref
  return systemDark() ? 'dark' : 'light'
}

/** Applies light/dark mode and the derived accent variables to <html>. */
export function applyTheme(settings: { accent_color?: string; theme?: string }): void {
  const pref = settings.theme ?? 'system'
  const mode = resolveMode(pref)
  const t = deriveAccent(settings.accent_color ?? '', mode)
  const root = document.documentElement
  root.dataset.theme = mode
  api.windowTheme(pref, mode === 'dark').catch(() => {})
  root.style.setProperty('--accent', t.accent)
  root.style.setProperty('--on-accent', t.onAccent)
  root.style.setProperty('--accent-ink', t.accentInk)
  root.style.setProperty('--accent-soft', t.accentSoft)
  root.style.setProperty('--out', t.out)
}

/** Re-applies the theme when Windows switches between light and dark, while pref is 'system'. */
export function watchSystemTheme(get: () => { accent_color?: string; theme?: string }): () => void {
  const mq = window.matchMedia('(prefers-color-scheme: dark)')
  const onChange = () => {
    if ((get().theme ?? 'system') === 'system') applyTheme(get())
  }
  mq.addEventListener('change', onChange)
  return () => mq.removeEventListener('change', onChange)
}
