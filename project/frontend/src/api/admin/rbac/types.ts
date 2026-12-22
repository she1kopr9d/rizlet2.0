export interface PermissionResponse {
    id: number
    code: string
    verbose_name: string
}

export interface RoleResponse {
    id: number
    verbose_name: string
    permissions: string[]
}

export interface RoleBrief {
    id: number
    verbose_name: string
}

export interface UserRolesResponse {
    user_id: number
    roles: RoleBrief[]
}

export interface CreateRolePayload {
    verbose_name: string
}
export interface RenameRolePayload {
    verbose_name: string
}
export interface AddRolePermissionsPayload {
    codes: string[]
}
export interface AssignUserRolePayload {
    role_id: number
}
