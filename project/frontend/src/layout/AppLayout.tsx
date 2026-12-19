// src/app/layout/AppLayout.tsx
import { useState } from 'react'
import { Link, NavLink, Outlet, useLocation, useNavigate } from 'react-router-dom'
import { LogOut, Menu as MenuIcon, Moon, Sun } from 'lucide-react'
import { cn } from '../lib/format'
import { Button, Drawer } from '../components/ui'
import { is_authorized, logout } from '../services/_token_service'
import { navGroups } from './nav'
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
      {navGroups.map((group) => (
        <div key={group.title} className={s.navGroup}>
          <p className={s.navLabel}>{group.title}</p>
          {group.items.map((item) => {
            const Icon = item.icon
            return (
              <NavLink
                key={item.to}
                to={item.to}
                end={item.end}
                onClick={onNavigate}
                className={({ isActive }) =>
                  cn(s.navLink, isActive && s.navLinkActive)
                }
              >
                <Icon size={15} />
                <span>{item.label}</span>
                {item.hint && <span className={s.navHint}>{item.hint}</span>}
              </NavLink>
            )
          })}
        </div>
      ))}
    </nav>
  )
}

function useBreadcrumb(): string {
  const { pathname } = useLocation()
  for (const group of navGroups) {
    for (const item of group.items) {
      const match = item.end
        ? pathname === item.to
        : pathname === item.to || pathname.startsWith(item.to + '/')
      if (match) return item.label
    }
  }
  return 'Страница'
}

export default function AppLayout() {
    const { theme, setTheme } = useTheme()
    const [navOpen, setNavOpen] = useState(false)
    const navigate = useNavigate()
    const breadcrumb = useBreadcrumb()
    const authed = is_authorized()

    const handleLogout = async () => {
        try {
            await logout();
        } finally {
            navigate('/login', { replace: true });
        }
    };

    return (
        <div className={s.shell}>
        <aside className={s.sidebar}>
            <Brand />
            <NavList />

            <div className={s.sidebarFoot}>
            {authed && (
                <button type="button" className={s.sidebarAction} onClick={handleLogout}>
                <LogOut size={15} /> Выйти
                </button>
            )}
            <button
                type="button"
                className={s.sidebarAction}
                onClick={() => setTheme(theme === 'dark' ? 'light' : 'dark')}
            >
                {theme === 'dark' ? <Sun size={15} /> : <Moon size={15} />}
                {theme === 'dark' ? 'Светлая тема' : 'Тёмная тема'}
            </button>
            </div>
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
                {authed && (
                <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    onClick={handleLogout}
                    iconLeft={<LogOut size={14} />}
                >
                    Выйти
                </Button>
                )}
            </div>
            </header>

            <div className={s.content}>
            <Outlet />
            </div>
        </div>

        <Drawer open={navOpen} onClose={() => setNavOpen(false)} title="Разделы" width={320}>
            <NavList onNavigate={() => setNavOpen(false)} />
        </Drawer>
        </div>
    )
}