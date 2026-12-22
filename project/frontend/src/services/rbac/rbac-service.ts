import { roleApi, roles_api } from '../../api/admin/rbac/roles'
import { permissions_api } from '../../api/admin/rbac/permissions'
import { collectPages } from '../../api/contracts'

export const listRoles = roles_api
export const listPermissions = permissions_api
export const {
    get: getRole,
    create: createRole,
    remove: removeRole,
    rename: renameRole,
    addPermissions,
    removePermission,
    forUser: getUserRoles,
    assign: assignRole,
    unassign: unassignRole,
} = roleApi

export function listAllRoles(signal: AbortSignal) {
    return collectPages(listRoles, signal)
}

export function listAllPermissions(signal: AbortSignal) {
    return collectPages(listPermissions, signal)
}
