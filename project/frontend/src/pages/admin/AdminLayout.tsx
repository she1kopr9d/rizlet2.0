import { Navigate, Outlet, useLocation, useNavigate } from 'react-router-dom'
import { Shield } from 'lucide-react'
import { EmptyState, Tabs } from '../../components/ui'
import { adminTabs } from './access'
import { useSessionProfile } from '../../hooks/useSessionProfile'
import s from './Admin.module.css'

export default function AdminLayout() {
    const profile = useSessionProfile()
    const { pathname } = useLocation()
    const navigate = useNavigate()
    const tabs = adminTabs.filter(
        (tab) =>
            profile?.permissions.includes(tab.permission) &&
            (!tab.additionalPermission || profile.permissions.includes(tab.additionalPermission)),
    )
    const referenceTabs = tabs.filter((tab) => tab.group === 'reference')
    const technicalTabs = tabs.filter((tab) => tab.group === 'technical')
    if (pathname === '/admin' && tabs.length)
        return (
            <Navigate to={referenceTabs.length ? '/admin/reference' : '/admin/technical'} replace />
        )
    if (pathname === '/admin/reference' && !referenceTabs.length && technicalTabs.length)
        return <Navigate to="/admin/technical" replace />
    if (pathname === '/admin/technical' && !technicalTabs.length && referenceTabs.length)
        return <Navigate to="/admin/reference" replace />

    const active = tabs.find((tab) => pathname === tab.to || pathname.startsWith(tab.to + '/'))
    const category =
        active?.group ??
        (pathname.startsWith('/admin/technical')
            ? 'technical'
            : pathname.startsWith('/admin/reference')
              ? 'reference'
              : undefined)
    const categoryTabs = category === 'technical' ? technicalTabs : referenceTabs
    return (
        <main className={s.workspace}>
            <header className={s.heading}>
                <span className={s.headingIcon}>
                    <Shield size={23} />
                </span>
                <div>
                    <h1>Администрирование</h1>
                    <p>Пользователи, материалы и обучение</p>
                </div>
            </header>
            {category && !!categoryTabs.length && (
                <Tabs
                    ariaLabel={category === 'technical' ? 'Техническое' : 'Справочники'}
                    value={active?.to ?? ''}
                    onChange={(to) => navigate(to)}
                    items={categoryTabs.map(({ to, icon: Icon, label }) => ({
                        value: to,
                        label: (
                            <span className={s.tabLabel}>
                                <Icon size={16} aria-hidden="true" />
                                {label}
                            </span>
                        ),
                    }))}
                />
            )}
            <div className={s.body}>
                {active ? (
                    <Outlet context={profile} />
                ) : category && categoryTabs.length ? (
                    <EmptyState
                        compact
                        title={
                            category === 'technical'
                                ? 'Выберите технический раздел'
                                : 'Выберите справочник'
                        }
                        description="Разделы доступны во вкладках выше."
                    />
                ) : (
                    <EmptyState compact title="Нет доступа к разделу" />
                )}
            </div>
        </main>
    )
}
