const languageNames = new Intl.DisplayNames(['ru'], { type: 'language', fallback: 'none' })

export function languageName(code: string) {
    return /^[a-z]{2}$/i.test(code)
        ? (languageNames.of(code.toLowerCase()) ?? code.toUpperCase())
        : code
}

export function deckDirection(deck: { source_code: string; target_code: string }) {
    return `${languageName(deck.target_code)} → ${languageName(deck.source_code)}`
}
