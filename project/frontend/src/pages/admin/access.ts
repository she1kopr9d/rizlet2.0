import { Users, Shield, KeyRound, Library, GraduationCap, Info, FlaskConical } from 'lucide-react'

export const adminTabs = [
    {
        to: '/admin/users',
        label: 'Пользователи',
        icon: Users,
        permission: 'users.read',
        group: 'reference',
    },
    {
        to: '/admin/materials',
        label: 'Материалы',
        icon: Library,
        permission: 'admin.panel',
        group: 'reference',
    },
    {
        to: '/admin/learning',
        label: 'Обучение',
        icon: GraduationCap,
        permission: 'admin.panel',
        additionalPermission: 'users.read',
        group: 'reference',
    },
    {
        to: '/admin/roles',
        label: 'Роли',
        icon: Shield,
        permission: 'roles.manage',
        group: 'reference',
    },
    {
        to: '/admin/permissions',
        label: 'Права',
        icon: KeyRound,
        permission: 'roles.manage',
        group: 'reference',
    },
    {
        to: '/admin/testing',
        label: 'Тестирование',
        icon: FlaskConical,
        permission: 'admin.panel',
        group: 'technical',
    },
    {
        to: '/admin/build-info',
        label: 'О сборке',
        icon: Info,
        permission: 'admin.panel',
        group: 'technical',
    },
]
