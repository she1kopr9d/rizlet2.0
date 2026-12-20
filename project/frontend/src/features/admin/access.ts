import { useOutletContext } from 'react-router-dom';
import { Users, Shield, KeyRound, Library, GraduationCap } from 'lucide-react';
import type { MeResponse } from '../../api/auth/me';

export const adminTabs = [
  { to: '/admin/users', label: 'Пользователи', icon: Users, permission: 'users.read' },
  { to: '/admin/materials', label: 'Материалы', icon: Library, permission: 'admin.panel' },
  { to: '/admin/learning', label: 'Обучение', icon: GraduationCap, permission: 'admin.panel', additionalPermission: 'users.read' },
  { to: '/admin/roles', label: 'Роли', icon: Shield, permission: 'roles.manage' },
  { to: '/admin/permissions', label: 'Права', icon: KeyRound, permission: 'roles.manage' },
];

export function useSessionProfile() {
  return useOutletContext<MeResponse | undefined>();
}
