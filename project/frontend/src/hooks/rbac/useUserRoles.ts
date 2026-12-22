import * as rbac from '../../services/rbac/rbac-service'
import { useCallback } from 'react'
import { useMutation, useResource } from '../useResource'
import type { AssignUserRolePayload } from '../../services/rbac/types'

export function useUserRoles(userId: number) {
    const load = useCallback(
        async (signal: AbortSignal) => {
            if (!Number.isInteger(userId) || userId < 1) throw new Error('Неверный id')
            return rbac.getUserRoles(userId, signal)
        },
        [userId],
    )
    const roles = useResource(load)
    const mutation = useMutation(roles.reload)
    return {
        ...roles,
        ...mutation,
        assign: (payload: AssignUserRolePayload) =>
            mutation.run(() => rbac.assignRole(userId, payload)),
        unassign: (id: number) => mutation.run(() => rbac.unassignRole(userId, id)),
    }
}
