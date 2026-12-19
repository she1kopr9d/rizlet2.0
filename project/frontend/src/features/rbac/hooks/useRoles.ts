import { useCallback } from 'react';
import { roleApi, roles_api } from '../../../api/admin/rbac/roles';
import { collectPages } from '../../../api/contracts';
import { usePagination } from '../../../hooks/usePagination';
import { useResource, useMutation } from '../../../hooks/useResource';
import type { CreateRolePayload, RenameRolePayload, AddRolePermissionsPayload } from '../types';

const allRoles = (signal: AbortSignal) => collectPages(roles_api, signal);

export function useAllRoles() {
  return useResource(allRoles);
}

export function useRoles() {
  const list = usePagination(roles_api);
  const mutation = useMutation(list.reload);
  return {
    ...list, ...mutation,
    create: (payload: CreateRolePayload) => mutation.run(() => roleApi.create(payload)),
    remove: (id: number) => mutation.run(() => roleApi.remove(id)),
  };
}

export function useRole(id: number) {
  const load = useCallback(async (signal: AbortSignal) => {
    if (!Number.isInteger(id) || id < 1) throw new Error('Неверный id');
    return roleApi.get(id, signal);
  }, [id]);
  const role = useResource(load);
  const mutation = useMutation(role.reload);
  return {
    ...role, ...mutation,
    rename: (payload: RenameRolePayload) => mutation.run(() => roleApi.rename(id, payload)),
    addPermissions: (payload: AddRolePermissionsPayload) => mutation.run(() => roleApi.addPermissions(id, payload)),
    removePermission: (code: string) => mutation.run(() => roleApi.removePermission(id, code)),
  };
}
