// src/app/layout/AppLayout.tsx
import { useState } from 'react'
import { Link, Navigate, NavLink, Outlet, useLocation, useNavigate } from 'react-router-dom'
import { LogOut, Menu as MenuIcon, Moon, Sun, Ellipsis, Shield, Settings2, UserRound } from 'lucide-react'
import { cn } from '../lib/format'
import { Alert, Button, Drawer, IconButton, Loader, Menu, type MenuItem } from '../components/ui'
import { is_authorized, logout } from '../services/_token_service'
import { navItems } from './nav'
import { me_api } from '../api/auth/me'
import { useResource } from '../hooks/useResource'
import { adminTabs } from '../features/admin/access'
import { useTheme } from './useTheme'
import s from './AppLayout.module.css'

function Brand() {
  return (
    <Link to="/" className={s.brand}>
      <span className={s.brandMark}>r</span>
      <span className={s.brandName}>rizlet</span>
    </Link>
  )
}

function NavList({ onNavigate }: { onNavigate?: () => void }) {
  return (
    <nav aria-label="Разделы" className={s.nav}>
      {navItems.map(({ to, label, icon: Icon, end }) => (
        <NavLink key={to} to={to} end={end} onClick={onNavigate}
          className={({ isActive }) => cn(s.navLink, isActive && s.navLinkActive)}>
          <Icon size={16} aria-hidden="true" />
          <span>{label}</span>
        </NavLink>
      ))}
    </nav>
  )
}

const loadProfile = (signal: AbortSignal) =>
  is_authorized() ? me_api(signal) : Promise.resolve(undefined)

export default function AppLayout() {
    const { theme, setTheme } = useTheme()
    const [navOpen, setNavOpen] = useState(false)
    const navigate = useNavigate()
    const location = useLocation()
    const adminPath = location.pathname === '/admin' || location.pathname.startsWith('/admin/')
    const settingsPath = location.pathname.startsWith('/settings/')
    const protectedPath = adminPath || settingsPath || location.pathname === '/profile'
    const breadcrumb = adminPath ? 'Администрирование' : settingsPath ? 'Настройки' : 'Профиль'
    const profile = useResource(loadProfile)
    const showAdmin = adminTabs.some(tab => profile.data?.permissions.includes(tab.permission))
    const authed = is_authorized()

    const handleLogout = async () => {
        try {
            await logout();
        } finally {
            navigate('/login', { replace: true });
        }
    };

    const profileActions: MenuItem[] = [
        {
            label: theme === 'dark' ? 'Светлая тема' : 'Тёмная тема',
            icon: theme === 'dark' ? <Sun size={16} /> : <Moon size={16} />,
            onClick: () => setTheme(theme === 'dark' ? 'light' : 'dark'),
        },
    ]
    if (authed) {
        profileActions.push({ label: 'Профиль', icon: <UserRound size={16} />, onClick: () => navigate('/profile') })
        profileActions.push({ label: 'Настройки', icon: <Settings2 size={16} />, onClick: () => navigate('/settings/sessions') })
    }
    if (authed && showAdmin) {
        profileActions.push({ label: 'Администрирование', icon: <Shield size={16} />, onClick: () => navigate('/admin') })
    }
    if (authed) {
        profileActions.push({
            label: 'Выйти',
            icon: <LogOut size={16} />,
            onClick: handleLogout,
            danger: true,
            separatorBefore: true,
        })
    }

    if (!authed && protectedPath) return <Navigate to="/login" replace state={{ from: location }} />

    return (
        <div className={s.shell}>
        <aside className={s.sidebar}>
            <Brand />
            <NavList />

        </aside>

        <div className={s.main}>
            <header className={s.topbar}>
            <button
                type="button"
                className={s.mobileMenu}
                onClick={() => setNavOpen(true)}
                aria-label="Открыть навигацию"
            >
                <MenuIcon size={18} />
            </button>

            <p className={s.breadcrumb}>
                rizlet <span aria-hidden="true">/</span> <strong>{breadcrumb}</strong>
            </p>

            <div className={s.topbarActions}>
                <Menu
                    trigger={<IconButton label="Действия профиля" aria-haspopup="menu"><Ellipsis size={20} /></IconButton>}
                    items={profileActions}
                />
            </div>
            </header>

            <div className={s.content}>
            {adminPath && profile.loading ? <div className={s.loading} role="status"><Loader />Загружаем права доступа…</div>
              : adminPath && profile.error ? <Alert tone="danger" title="Не удалось загрузить права доступа" action={<Button variant="secondary" onClick={profile.reload}>Повторить</Button>}>{profile.error}</Alert>
              : <Outlet context={profile.data} />}
            </div>
        </div>

        <Drawer open={navOpen} onClose={() => setNavOpen(false)} title="Разделы" width={320}>
            <NavList onNavigate={() => setNavOpen(false)} />
        </Drawer>
        </div>
    )
}