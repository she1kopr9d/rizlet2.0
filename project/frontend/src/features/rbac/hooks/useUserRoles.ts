import { useCallback } from 'react';
import { roleApi } from '../../../api/admin/rbac/roles';
import { useMutation, useResource } from '../../../hooks/useResource';
import type { AssignUserRolePayload } from '../types';

export function useUserRoles(userId: number) {
  const load = useCallback(async (signal: AbortSignal) => {
    if (!Number.isInteger(userId) || userId < 1) throw new Error('Неверный id');
    return roleApi.forUser(userId, signal);
  }, [userId]);
  const roles = useResource(load);
  const mutation = useMutation(roles.reload);
  return {
    ...roles, ...mutation,
    assign: (payload: AssignUserRolePayload) => mutation.run(() => roleApi.assign(userId, payload)),
    unassign: (id: number) => mutation.run(() => roleApi.unassign(userId, id)),
  };
}
