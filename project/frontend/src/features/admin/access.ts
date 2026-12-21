import { useOutletContext } from 'react-router-dom';
import { Users, Shield, KeyRound, Library, GraduationCap, Info, FlaskConical, ChartNoAxesCombined } from 'lucide-react';
import type { MeResponse } from '../../api/auth/me';

export const adminTabs = [
  { to: '/admin/users', label: 'Пользователи', icon: Users, permission: 'users.read' },
  { to: '/admin/materials', label: 'Материалы', icon: Library, permission: 'admin.panel' },
  { to: '/admin/learning', label: 'Обучение', icon: GraduationCap, permission: 'admin.panel', additionalPermission: 'users.read' },
  { to: '/admin/analytics', label: 'Аналитика', icon: ChartNoAxesCombined, permission: 'analytics.view' },
  { to: '/admin/roles', label: 'Роли', icon: Shield, permission: 'roles.manage' },
  { to: '/admin/permissions', label: 'Права', icon: KeyRound, permission: 'roles.manage' },
  { to: '/admin/build-info', label: 'О сборке', icon: Info, permission: 'admin.panel' },
  { to: '/admin/testing', label: 'Тестирование', icon: FlaskConical, permission: 'admin.panel' },
];

export function useSessionProfile() {
  return useOutletContext<MeResponse | undefined>();
}
