// One easing curve for the whole app: cubic-bezier(0.22, 1, 0.36, 1), approximated for Svelte transitions.
export { quintOut as ease } from 'svelte/easing'

export const reducedMotion = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches

/** Duration in ms, or 0 when the user asked Windows to reduce animations. */
export const dur = (ms: number) => (reducedMotion() ? 0 : ms)
