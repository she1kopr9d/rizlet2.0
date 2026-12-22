import { useCallback } from 'react'
import { usePagination } from '../usePagination'
import type { PaginationParams } from '../../api/contracts'
import * as rbac from '../../services/rbac/rbac-service'

function useAssignmentPages<T>(
    load: (
        available: boolean,
        params: PaginationParams,
        signal?: AbortSignal,
    ) => Promise<import('../../api/contracts').PaginatedResponse<T>>,
) {
    const assigned = usePagination(
        useCallback(
            (params: PaginationParams, signal?: AbortSignal) => load(false, params, signal),
            [load],
        ),
    )
    const available = usePagination(
        useCallback(
            (params: PaginationParams, signal?: AbortSignal) => load(true, params, signal),
            [load],
        ),
    )
    return {
        assigned,
        available,
        loading: assigned.loading || available.loading,
        error: assigned.error || available.error,
        reload: () => {
            assigned.reload()
            available.reload()
        },
    }
}
export function useRolePermissions(id: number) {
    return useAssignmentPages(
        useCallback(
            (available: boolean, params: PaginationParams, signal?: AbortSignal) =>
                rbac.listPermissions({ ...params, role_id: id, available }, signal),
            [id],
        ),
    )
}
export function useAssignedRoles(id: number) {
    return useAssignmentPages(
        useCallback(
            (available: boolean, params: PaginationParams, signal?: AbortSignal) =>
                rbac.getUserRoles(id, available, params, signal),
            [id],
        ),
    )
}
