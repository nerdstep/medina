import { useSyncExternalStore } from 'react'

/** What the person chose: light or dark as the system has it, or always one of them. */
export type ColorScheme = 'system' | 'light' | 'dark'

// The same key in every app. Each app's webview has its own storage, so they don't share it.
const KEY = 'color-scheme'

const listeners = new Set<() => void>()

/** The choice as it's saved. */
export function colorScheme(): ColorScheme {
  const saved = localStorage.getItem(KEY)
  return saved === 'light' || saved === 'dark' ? saved : 'system'
}

// The theme reads the choice from a class on `<html>`: `light`, `dark` or neither.
function apply() {
  const scheme = colorScheme()
  document.documentElement.classList.toggle('light', scheme === 'light')
  document.documentElement.classList.toggle('dark', scheme === 'dark')
  for (const changed of listeners) changed()
}

/** Saves the choice and shows it straight away, in every window of the app. */
export function setColorScheme(scheme: ColorScheme) {
  if (scheme === 'system') localStorage.removeItem(KEY)
  else localStorage.setItem(KEY, scheme)
  apply()
}

/**
 * Shows the saved choice. An app calls this once, before its first render.
 *
 * `tell` hears the choice now and each time it changes, so the app can pass it on: to Tauri,
 * for the window's title bar.
 */
export function startColorScheme(tell?: (scheme: ColorScheme) => void) {
  if (tell) listeners.add(() => tell(colorScheme()))
  // Another window of the app changed it.
  window.addEventListener('storage', (event) => {
    if (event.key === KEY || event.key === null) apply()
  })
  apply()
}

function watch(changed: () => void) {
  listeners.add(changed)
  return () => {
    listeners.delete(changed)
  }
}

/** The choice, for a component that shows it. */
export function useColorScheme(): ColorScheme {
  return useSyncExternalStore(watch, colorScheme)
}

// Looked up when it's first needed, so the file can be imported where there's no window.
const systemDark = () => window.matchMedia('(prefers-color-scheme: dark)')

function watchDark(changed: () => void) {
  const system = systemDark()
  system.addEventListener('change', changed)
  const stop = watch(changed)
  return () => {
    system.removeEventListener('change', changed)
    stop()
  }
}

/**
 * Whether the app is dark right now, from the choice and the system. For code that reads a
 * color out of the theme, to draw on a canvas for example, and has to read it again when this
 * changes.
 */
export function useIsDark(): boolean {
  return useSyncExternalStore(watchDark, () => {
    const scheme = colorScheme()
    return scheme === 'system' ? systemDark().matches : scheme === 'dark'
  })
}
