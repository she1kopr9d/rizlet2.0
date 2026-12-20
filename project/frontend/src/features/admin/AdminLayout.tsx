import { Navigate, Outlet, useLocation, useNavigate } from 'react-router-dom';
import { Shield } from 'lucide-react';
import { EmptyState, Tabs } from '../../components/ui';
import { adminTabs, useSessionProfile } from './access';
import s from './Admin.module.css';

export default function AdminLayout() {
  const profile = useSessionProfile();
  const { pathname } = useLocation();
  const navigate = useNavigate();
  const tabs = adminTabs.filter(tab => profile?.permissions.includes(tab.permission) && (!tab.additionalPermission || profile.permissions.includes(tab.additionalPermission)));
  if (pathname === '/admin' && tabs.length) return <Navigate to={tabs[0].to} replace />;

  const active = tabs.find(tab => pathname === tab.to || pathname.startsWith(tab.to + '/'));
  return (
    <main className={s.workspace}>
      <header className={s.heading}>
        <span className={s.headingIcon}><Shield size={23} /></span>
        <div><h1>Администрирование</h1><p>Пользователи, материалы и обучение</p></div>
      </header>
      {!!tabs.length && (
        <Tabs
          className={s.tabs}
          ariaLabel="Администрирование"
          value={active?.to ?? ''}
          onChange={to => navigate(to)}
          items={tabs.map(({ to, icon: Icon, label }) => ({
            value: to,
            label: <span className={s.tabLabel}><Icon size={16} aria-hidden="true" />{label}</span>,
          }))}
        />
      )}
      <div className={s.body}>
        {active ? <Outlet context={profile} /> : <EmptyState compact title="Нет доступа к разделу" />}
      </div>
    </main>
  );
}
