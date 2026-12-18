// Framework-free i18n helpers (unit-tested). The reactive layer lives in ./index.svelte.ts.

export type Locale = 'fr' | 'en'
export type Params = Record<string, string | number>

/** Parses a Rust message key such as `unit.exists|code=V-1`. Null for free text. */
export function parseMessage(text: string): { key: string; params: Record<string, string> } | null {
  const [key, ...rest] = text.split('|')
  if (!/^[a-z_]+(\.[a-z_]+)+$/.test(key)) return null
  const params: Record<string, string> = {}
  for (const part of rest) {
    const i = part.indexOf('=')
    if (i > 0)
      params[part.slice(0, i)] = part
        .slice(i + 1)
        .replaceAll('¦', '|')
        .replaceAll('＝', '=')
  }
  return { key, params }
}

export function interpolate(template: string, params: Params = {}): string {
  return template.replace(/\{(\w+)\}/g, (m, name) => (name in params ? String(params[name]) : m))
}

/** Explicit setting wins; empty setting follows the system language (English or French). */
export function resolveLocale(setting: string | undefined, systemLanguage: string): Locale {
  if (setting === 'fr' || setting === 'en') return setting
  return systemLanguage.toLowerCase().startsWith('en') ? 'en' : 'fr'
}
