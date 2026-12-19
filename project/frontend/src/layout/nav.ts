// src/app/layout/nav.ts
import { Key, Package, Shield, User, Users } from 'lucide-react'
import type { LucideIcon } from 'lucide-react'

export interface NavItem {
  to: string
  label: string
  icon: LucideIcon
  end?: boolean
  hint?: string
}

export interface NavGroup {
  title: string
  items: NavItem[]
}

export const navGroups: NavGroup[] = [
  {
    title: 'Обзор',
    items: [{ to: '/showcase', label: 'UI-кит', icon: Package, end: true }],
  },
  {
    title: 'Аккаунт',
    items: [{ to: '/', label: 'Профиль', icon: User }],
  },
  {
    title: 'Администрирование',
    items: [
      { to: '/rbac/roles', label: 'Роли', icon: Shield },
      { to: '/rbac/permissions', label: 'Права', icon: Key },
      { to: '/admin/users', label: 'Пользователи', icon: Users },
    ],
  },
]