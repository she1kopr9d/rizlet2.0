import { useEffect, useState } from 'react'
import { loadTheme, saveTheme } from '../services/theme-service'

export function useTheme() {
    const [theme, setTheme] = useState(loadTheme)

    useEffect(() => {
        document.documentElement.dataset.theme = theme
        saveTheme(theme)
    }, [theme])

    return { theme, setTheme }
}
