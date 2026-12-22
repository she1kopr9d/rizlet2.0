import * as rbac from '../../services/rbac/rbac-service'
import { useAssignedRoles } from './useAssignments'
import { useMutation } from '../useResource'
import type { AssignUserRolePayload } from '../../services/rbac/types'

export function useUserRoles(userId: number) {
    const roles = useAssignedRoles(userId)
    const mutation = useMutation(roles.reload)
    return {
        ...roles,
        ...mutation,
        assign: (payload: AssignUserRolePayload) =>
            mutation.run(() => rbac.assignRole(userId, payload)),
        unassign: (id: number) => mutation.run(() => rbac.unassignRole(userId, id)),
    }
}
