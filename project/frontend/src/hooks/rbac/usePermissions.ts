import * as rbac from '../../services/rbac/rbac-service'
import { usePagination } from '../usePagination'
import { useResource } from '../useResource'

export function usePermissions() {
    return usePagination(rbac.listPermissions)
}

export function useAllPermissions() {
    return useResource(rbac.listAllPermissions)
}
