const FALLBACK_NAME = 'Ma résidence'
const ARTICLES = new Set(['de', 'des', 'du', 'la', 'le', 'les', 'l', 'd', 'et', 'au', 'aux'])

export function communityName(settings: Record<string, string | undefined>, fallback = FALLBACK_NAME): string {
  return settings.community_name?.trim() || fallback
}

/** Up to two initials for the sidebar monogram, ignoring French articles. */
export function initials(name: string): string {
  const words = (name.trim() || FALLBACK_NAME).split(/[\s'’-]+/).filter((w) => w && !ARTICLES.has(w.toLowerCase()))
  return words
    .slice(0, 2)
    .map((w) => w[0].toLocaleUpperCase('fr'))
    .join('')
}

/** Lower case without accents, for searching. */
export function fold(s: string): string {
  return s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
}
