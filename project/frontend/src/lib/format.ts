export function cn(...parts: Array<string | false | null | undefined>): string {
    return parts.filter(Boolean).join(' ')
}

export function plural(n: number, one: string, few: string, many: string): string {
    const abs = Math.abs(n) % 100
    const last = abs % 10
    if (abs > 10 && abs < 20) return many
    if (last > 1 && last < 5) return few
    if (last === 1) return one
    return many
}

export const pluralize = (n: number, forms: [string, string, string]) => plural(n, ...forms)

export function formatNumber(n: number): string {
    return new Intl.NumberFormat('ru-RU').format(n)
}

export function formatDate(iso: string, opts: Intl.DateTimeFormatOptions = {}): string {
    return new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'short', ...opts }).format(
        new Date(iso),
    )
}

export function formatDateTime(iso: string): string {
    return new Intl.DateTimeFormat('ru-RU', {
        day: 'numeric',
        month: 'short',
        hour: '2-digit',
        minute: '2-digit',
    }).format(new Date(iso))
}

export function relativeTime(iso: string, now = new Date()): string {
    const diff = new Date(iso).getTime() - now.getTime()
    const abs = Math.abs(diff)
    const min = 60_000
    const hour = 3_600_000
    const day = 86_400_000
    if (abs < min) return diff < 0 ? 'только что' : 'через минуту'
    if (abs < hour) {
        const v = Math.round(abs / min)
        return diff < 0
            ? `${v} ${plural(v, 'минуту', 'минуты', 'минут')} назад`
            : `через ${v} ${plural(v, 'минуту', 'минуты', 'минут')}`
    }
    if (abs < day) {
        const v = Math.round(abs / hour)
        return diff < 0
            ? `${v} ${plural(v, 'час', 'часа', 'часов')} назад`
            : `через ${v} ${plural(v, 'час', 'часа', 'часов')}`
    }
    if (abs < day * 30) {
        const v = Math.round(abs / day)
        return diff < 0
            ? `${v} ${plural(v, 'день', 'дня', 'дней')} назад`
            : `через ${v} ${plural(v, 'день', 'дня', 'дней')}`
    }
    return formatDate(iso)
}

export function initials(name: string): string {
    const parts = name
        .trim()
        .split(/[\s._-]+/)
        .filter(Boolean)
    if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase()
    return (parts[0][0] + parts[1][0]).toUpperCase()
}

export function clamp(v: number, min: number, max: number): number {
    return Math.min(max, Math.max(min, v))
}

export function pct(v: number, total: number): number {
    if (!total) return 0
    return Math.round((v / total) * 100)
}

export function greeting(date = new Date()): string {
    const h = date.getHours()
    if (h < 5) return 'Доброй ночи'
    if (h < 12) return 'Доброе утро'
    if (h < 18) return 'Добрый день'
    return 'Добрый вечер'
}

export function formatMinutes(minutes: number): string {
    const h = Math.floor(minutes / 60)
    const m = minutes % 60
    if (!h) return `${m} мин`
    if (!m) return `${h} ч`
    return `${h} ч ${m} мин`
}

export function uid(prefix = 'id'): string {
    return `${prefix}_${Math.random().toString(36).slice(2, 9)}`
}

export function seeded(seed: number): () => number {
    let s = seed % 2147483647
    if (s <= 0) s += 2147483646
    return () => {
        s = (s * 16807) % 2147483647
        return (s - 1) / 2147483646
    }
}

export function hashString(str: string): number {
    let h = 0
    for (let i = 0; i < str.length; i += 1) h = (h * 31 + str.charCodeAt(i)) | 0
    return Math.abs(h)
}

export const languageLabel: Record<string, string> = {
    en: 'Английский',
    es: 'Испанский',
    fr: 'Французский',
    de: 'Немецкий',
    it: 'Итальянский',
    ja: 'Японский',
    ko: 'Корейский',
    ar: 'Арабский',
}

export const languageShort: Record<string, string> = {
    en: 'EN',
    es: 'ES',
    fr: 'FR',
    de: 'DE',
    it: 'IT',
    ja: 'JA',
    ko: 'KO',
    ar: 'AR',
}

export const languageSpeech: Record<string, string> = {
    en: 'en-US',
    es: 'es-ES',
    fr: 'fr-FR',
    de: 'de-DE',
    it: 'it-IT',
    ja: 'ja-JP',
    ko: 'ko-KR',
    ar: 'ar-SA',
}
