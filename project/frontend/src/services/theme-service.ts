import { localStorageAdapter } from '../utils/storage/adapters'

export type Theme = 'light' | 'dark'
const STORAGE_KEY = 'rizlet.ui.theme'

export function loadTheme(): Theme {
    try {
        const stored = localStorageAdapter.getItem(STORAGE_KEY)
        if (stored === 'light' || stored === 'dark') return stored
    } catch {
        // Browser storage can be disabled.
    }

    return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
}

export function saveTheme(theme: Theme): void {
    try {
        localStorageAdapter.setItem(STORAGE_KEY, theme)
    } catch {
        // The theme still applies for the current session.
    }
}
