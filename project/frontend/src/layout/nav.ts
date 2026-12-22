import {
    BookOpen,
    Compass,
    GraduationCap,
    RotateCcw,
    UserRound,
    ChartNoAxesCombined,
    Shield,
} from 'lucide-react'

export const navGroups = [
    {
        label: 'Учёба',
        icon: GraduationCap,
        items: [
            { to: '/progress', label: 'Обучение', icon: BookOpen, end: true },
            { to: '/review', label: 'Повторение', icon: RotateCcw, end: true },
        ],
    },
    {
        label: 'Личное',
        icon: UserRound,
        items: [
            { to: '/profile', label: 'Профиль', icon: UserRound, end: true },
            { to: '/decks/mine', label: 'Мои словари', icon: BookOpen, end: true },
            { to: '/decks/words', label: 'Вокабуляр', icon: BookOpen, end: true },
        ],
    },
]

export const catalogItem = {
    to: '/decks/browse',
    label: 'Каталог словарей',
    icon: Compass,
    end: true,
}
export const adminItem = { to: '/admin', label: 'Администрирование', icon: Shield, end: false }
export const analyticsItem = {
    to: '/admin/analytics',
    label: 'Аналитика',
    icon: ChartNoAxesCombined,
    end: false,
}
