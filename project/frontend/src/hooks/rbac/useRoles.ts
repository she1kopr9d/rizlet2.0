import * as rbac from '../../services/rbac/rbac-service'
import { useCallback } from 'react'
import { usePagination } from '../usePagination'
import { useResource, useMutation } from '../useResource'
import type {
    CreateRolePayload,
    RenameRolePayload,
    AddRolePermissionsPayload,
} from '../../services/rbac/types'

export function useAllRoles() {
    return useResource(rbac.listAllRoles)
}

export function useRoles() {
    const list = usePagination(rbac.listRoles)
    const mutation = useMutation(list.reload)
    return {
        ...list,
        ...mutation,
        create: (payload: CreateRolePayload) => mutation.run(() => rbac.createRole(payload)),
        remove: (id: number) => mutation.run(() => rbac.removeRole(id)),
    }
}

export function useRole(id: number) {
    const load = useCallback(
        async (signal: AbortSignal) => {
            if (!Number.isInteger(id) || id < 1) throw new Error('Неверный id')
            return rbac.getRole(id, signal)
        },
        [id],
    )
    const role = useResource(load)
    const mutation = useMutation(role.reload)
    return {
        ...role,
        ...mutation,
        rename: (payload: RenameRolePayload) => mutation.run(() => rbac.renameRole(id, payload)),
        addPermissions: (payload: AddRolePermissionsPayload) =>
            mutation.run(() => rbac.addPermissions(id, payload)),
        removePermission: (code: string) => mutation.run(() => rbac.removePermission(id, code)),
    }
}
