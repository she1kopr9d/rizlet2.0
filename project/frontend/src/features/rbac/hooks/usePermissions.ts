import { permissions_api } from '../../../api/admin/rbac/permissions';
import { collectPages } from '../../../api/contracts';
import { usePagination } from '../../../hooks/usePagination';
import { useResource } from '../../../hooks/useResource';

const allPermissions = (signal: AbortSignal) => collectPages(permissions_api, signal);

export function usePermissions() {
  return usePagination(permissions_api);
}

export function useAllPermissions() {
  return useResource(allPermissions);
}
