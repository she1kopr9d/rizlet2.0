import * as rbac from '../../services/rbac/rbac-service'
import { usePagination } from '../usePagination'

export function usePermissions() {
    return usePagination(rbac.listPermissions)
}
