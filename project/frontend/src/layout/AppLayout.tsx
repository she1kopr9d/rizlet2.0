import { useState } from 'react'
import { Link, Navigate, NavLink, Outlet, useLocation, useNavigate } from 'react-router-dom'
import {
    LogOut,
    Menu as MenuIcon,
    Moon,
    Sun,
    Ellipsis,
    Settings2,
    UserRound,
    ChevronDown,
    FolderTree,
    Wrench,
} from 'lucide-react'
import { cn } from '../lib/format'
import {
    Alert,
    Avatar,
    Button,
    Drawer,
    IconButton,
    Loader,
    Menu,
    type MenuItem,
} from '../components/ui'
import { is_authorized, logout_request, me_request } from '../services/auth_service'
import { adminItem, analyticsItem, catalogItem, navGroups } from './nav'
import { avatarUrl } from '../services/profile-service'
import { useResource } from '../hooks/useResource'
import { useTheme } from './useTheme'
import { adminTabs } from '../pages/admin/access'
import s from './AppLayout.module.css'

function Brand() {
    return (
        <Link to="/" className={s.brand}>
            <span className={s.brandMark}>r</span>
            <span className={s.brandName}>rizlet</span>
        </Link>
    )
}

function NavList({
    onNavigate,
    permissions = [],
}: {
    onNavigate?: () => void
    permissions?: string[]
}) {
    const { pathname, search } = useLocation()
    const showAdmin = permissions.some((permission) =>
        ['admin.panel', 'users.read', 'roles.manage'].includes(permission),
    )
    const showAnalytics = permissions.includes('analytics.view')
    const inAnalytics = pathname.startsWith('/admin/analytics')
    const visibleAdminTabs = adminTabs.filter(
        (tab) =>
            permissions.includes(tab.permission) &&
            (!tab.additionalPermission || permissions.includes(tab.additionalPermission)),
    )
    const analyticsView =
        new URLSearchParams(search).get('view') === 'research' ? 'research' : 'system'
    return (
        <nav aria-label="Разделы" className={s.nav}>
            <NavLink
                to={catalogItem.to}
                end={catalogItem.end}
                onClick={onNavigate}
                className={({ isActive }) => cn(s.navLink, isActive && s.navLinkActive)}
            >
                <catalogItem.icon size={16} aria-hidden="true" />
                <span>{catalogItem.label}</span>
            </NavLink>
            {navGroups.map((group) => (
                <NavGroup key={group.label} group={group} onNavigate={onNavigate} />
            ))}
            {showAdmin && (
                <CollapsibleWorkspace
                    label={adminItem.label}
                    icon={adminItem.icon}
                    active={pathname.startsWith('/admin') && !inAnalytics}
                    onNavigate={onNavigate}
                    items={[
                        ...(visibleAdminTabs.some((tab) => tab.group === 'reference')
                            ? [
                                  {
                                      to: '/admin/reference',
                                      label: 'Справочники',
                                      icon: FolderTree,
                                      active:
                                          pathname.startsWith('/admin/reference') ||
                                          visibleAdminTabs.some(
                                              (tab) =>
                                                  tab.group === 'reference' &&
                                                  (pathname === tab.to ||
                                                      pathname.startsWith(tab.to + '/')),
                                          ),
                                  },
                              ]
                            : []),
                        ...(visibleAdminTabs.some((tab) => tab.group === 'technical')
                            ? [
                                  {
                                      to: '/admin/technical',
                                      label: 'Техническое',
                                      icon: Wrench,
                                      active:
                                          pathname.startsWith('/admin/technical') ||
                                          visibleAdminTabs.some(
                                              (tab) =>
                                                  tab.group === 'technical' && pathname === tab.to,
                                          ),
                                  },
                              ]
                            : []),
                    ]}
                />
            )}
            {showAnalytics && (
                <CollapsibleWorkspace
                    label={analyticsItem.label}
                    icon={analyticsItem.icon}
                    active={inAnalytics}
                    onNavigate={onNavigate}
                    items={[
                        {
                            to: '/admin/analytics?view=system',
                            label: 'Аналитика системы',
                            active: analyticsView === 'system',
                        },
                        {
                            to: '/admin/analytics?view=research',
                            label: 'Исследовательская аналитика',
                            active: analyticsView === 'research',
                        },
                    ]}
                />
            )}
        </nav>
    )
}

function CollapsibleWorkspace({
    label,
    icon: Icon,
    active,
    items,
    onNavigate,
}: {
    label: string
    icon: typeof adminItem.icon
    active: boolean
    items: { to: string; label: string; icon?: typeof FolderTree; active: boolean }[]
    onNavigate?: () => void
}) {
    const [open, setOpen] = useState(active)
    const [wasActive, setWasActive] = useState(active)
    if (wasActive !== active) {
        setWasActive(active)
        if (active) setOpen(true)
    }
    return (
        <section className={cn(s.navGroup, active && s.navGroupActive)}>
            <button
                type="button"
                className={s.navGroupToggle}
                aria-expanded={open}
                onClick={() => setOpen((value) => !value)}
            >
                <Icon size={16} aria-hidden="true" />
                <span>{label}</span>
                <ChevronDown
                    size={15}
                    className={cn(s.navChevron, open && s.navChevronOpen)}
                    aria-hidden="true"
                />
            </button>
            {open && (
                <div className={s.navChildren}>
                    {items.map(({ to, label: itemLabel, icon: ItemIcon, active: itemActive }) => (
                        <Link
                            key={to}
                            to={to}
                            onClick={onNavigate}
                            aria-current={itemActive ? 'page' : undefined}
                            className={cn(s.navLink, s.navChild, itemActive && s.navLinkActive)}
                        >
                            {ItemIcon && <ItemIcon size={15} aria-hidden="true" />}
                            <span>{itemLabel}</span>
                        </Link>
                    ))}
                </div>
            )}
        </section>
    )
}

function NavGroup({
    group,
    onNavigate,
}: {
    group: (typeof navGroups)[number]
    onNavigate?: () => void
}) {
    const { pathname } = useLocation()
    const [open, setOpen] = useState(true)
    const active = group.items.some(
        (item) => pathname === item.to || pathname.startsWith(item.to + '/'),
    )
    const Icon = group.icon
    return (
        <section className={cn(s.navGroup, active && s.navGroupActive)}>
            <button
                type="button"
                className={s.navGroupToggle}
                aria-expanded={open}
                onClick={() => setOpen((value) => !value)}
            >
                <Icon size={16} aria-hidden="true" />
                <span>{group.label}</span>
                <ChevronDown
                    size={15}
                    className={cn(s.navChevron, open && s.navChevronOpen)}
                    aria-hidden="true"
                />
            </button>
            {open && (
                <div className={s.navChildren}>
                    {group.items.map(({ to, label, icon: ItemIcon, end }) => (
                        <NavLink
                            key={to}
                            to={to}
                            end={end}
                            onClick={onNavigate}
                            className={({ isActive }) =>
                                cn(
                                    s.navLink,
                                    s.navChild,
                                    (isActive ||
                                        (to === '/progress' &&
                                            pathname.startsWith('/learning/'))) &&
                                        s.navLinkActive,
                                )
                            }
                        >
                            <ItemIcon size={15} aria-hidden="true" />
                            <span>{label}</span>
                        </NavLink>
                    ))}
                </div>
            )}
        </section>
    )
}

function SidebarAccount({
    profile,
    items,
}: {
    profile?: Awaited<ReturnType<typeof me_request>>
    items: MenuItem[]
}) {
    return (
        <div className={s.sidebarAccount}>
            {profile ? (
                <Link className={s.accountIdentity} to="/profile">
                    <Avatar
                        name={profile.display_name}
                        src={avatarUrl(profile.avatar_asset_id)}
                        size={34}
                    />
                    <span className={s.accountName}>{profile.display_name}</span>
                </Link>
            ) : (
                <span className={s.accountIdentity}>
                    <span className={s.accountPlaceholder}>
                        <UserRound size={17} />
                    </span>
                    <span className={s.accountName}>Аккаунт</span>
                </span>
            )}
            <Menu
                className={s.sidebarMenu}
                placement="above"
                width={232}
                items={items}
                trigger={
                    <IconButton label="Настройки профиля" className={s.accountMenuButton}>
                        <Ellipsis size={18} />
                    </IconButton>
                }
            />
        </div>
    )
}

const loadProfile = (signal: AbortSignal) =>
    is_authorized() ? me_request(signal) : Promise.resolve(undefined)

export default function AppLayout() {
    const { theme, setTheme } = useTheme()
    const [navOpen, setNavOpen] = useState(false)
    const navigate = useNavigate()
    const location = useLocation()
    const adminRoute = location.pathname === '/admin' || location.pathname.startsWith('/admin/')
    const adminPath = adminRoute && !location.pathname.startsWith('/admin/analytics')
    const analyticsPath = location.pathname.startsWith('/admin/analytics')
    const settingsPath = location.pathname.startsWith('/settings/')
    const decksPath = location.pathname === '/decks' || location.pathname.startsWith('/decks/')
    const learningPath =
        location.pathname === '/progress' ||
        location.pathname === '/review' ||
        location.pathname.startsWith('/learning/')
    const profilePath = location.pathname === '/profile' || /^\/[^/]+$/.test(location.pathname)
    const protectedPath = adminRoute || settingsPath || decksPath || profilePath
    const breadcrumb = adminPath
        ? 'Администрирование'
        : analyticsPath
          ? 'Аналитика'
          : settingsPath
            ? 'Настройки'
            : learningPath
              ? 'Учёба'
              : decksPath
                ? location.pathname === '/decks/browse'
                    ? 'Каталог словарей'
                    : 'Личное'
                : profilePath
                  ? 'Личное'
                  : 'Rizlet'
    const profile = useResource(loadProfile)
    const authed = is_authorized()

    const handleLogout = async () => {
        try {
            await logout_request()
        } finally {
            navigate('/login', { replace: true })
        }
    }

    const profileActions: MenuItem[] = [
        {
            label: theme === 'dark' ? 'Светлая тема' : 'Тёмная тема',
            icon: theme === 'dark' ? <Sun size={16} /> : <Moon size={16} />,
            onClick: () => setTheme(theme === 'dark' ? 'light' : 'dark'),
        },
    ]
    if (authed) {
        profileActions.push({
            label: 'Профиль',
            icon: <UserRound size={16} />,
            onClick: () => navigate('/profile'),
        })
        profileActions.push({
            label: 'Настройки',
            icon: <Settings2 size={16} />,
            onClick: () => navigate('/settings/sessions'),
        })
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
                <div className={s.sidebarContext}>
                    <span>/</span>
                    <strong>{breadcrumb}</strong>
                </div>
                <NavList permissions={profile.data?.permissions} />
                <div className={s.sidebarFooter}>
                    <SidebarAccount profile={profile.data} items={profileActions} />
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
                        <strong>{breadcrumb}</strong>
                    </p>
                </header>

                <div className={s.content}>
                    {adminPath && profile.loading ? (
                        <div className={s.loading} role="status">
                            <Loader />
                            Загружаем права доступа…
                        </div>
                    ) : adminPath && profile.error ? (
                        <Alert
                            tone="danger"
                            title="Не удалось загрузить права доступа"
                            action={
                                <Button variant="secondary" onClick={profile.reload}>
                                    Повторить
                                </Button>
                            }
                        >
                            {profile.error}
                        </Alert>
                    ) : (
                        <Outlet context={profile.data} />
                    )}
                </div>
            </div>

            <Drawer open={navOpen} onClose={() => setNavOpen(false)} title="Разделы" width={320}>
                <div className={s.drawerContent}>
                    <Brand />
                    <div className={s.sidebarContext}>
                        <span>/</span>
                        <strong>{breadcrumb}</strong>
                    </div>
                    <NavList
                        permissions={profile.data?.permissions}
                        onNavigate={() => setNavOpen(false)}
                    />
                    <div className={s.sidebarFooter}>
                        <SidebarAccount profile={profile.data} items={profileActions} />
                    </div>
                </div>
            </Drawer>
        </div>
    )
}
