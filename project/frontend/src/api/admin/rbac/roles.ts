import { get_auth_client } from '../../../services/_token_service'
import type { PageLoader } from '../../contracts'
import type {
    AddRolePermissionsPayload,
    AssignUserRolePayload,
    CreateRolePayload,
    RenameRolePayload,
    RoleResponse,
    RoleBrief,
} from './types'

const path = '/admin/roles'
const userPath = (id: number) => '/admin/users/' + id + '/roles'

export const roles_api: PageLoader<RoleResponse> = async (params, signal) =>
    (await get_auth_client()).getPage<RoleResponse>(path, params, signal)

export const roleApi = {
    async get(id: number, signal: AbortSignal) {
        return (await get_auth_client()).get<RoleResponse>(path + '/' + id, { signal })
    },
    async create(payload: CreateRolePayload) {
        return (await get_auth_client()).post<RoleResponse>(path, payload)
    },
    async rename(id: number, payload: RenameRolePayload) {
        return (await get_auth_client()).put<RoleResponse>(path + '/' + id, payload)
    },
    async remove(id: number) {
        await (await get_auth_client()).delete<void>(path + '/' + id)
    },
    async addPermissions(id: number, payload: AddRolePermissionsPayload) {
        return (await get_auth_client()).post<RoleResponse>(
            path + '/' + id + '/permissions',
            payload,
        )
    },
    async removePermission(id: number, code: string) {
        return (await get_auth_client()).delete<RoleResponse>(
            path + '/' + id + '/permissions/' + encodeURIComponent(code),
        )
    },
    async forUser(
        id: number,
        available: boolean,
        params: import('../../contracts').PaginationParams,
        signal?: AbortSignal,
    ) {
        return (await get_auth_client()).getPage<RoleBrief>(
            userPath(id),
            { ...params, available },
            signal,
        )
    },
    async assign(id: number, payload: AssignUserRolePayload) {
        await (await get_auth_client()).post<void>(userPath(id), payload)
    },
    async unassign(id: number, roleId: number) {
        await (await get_auth_client()).delete<void>(userPath(id) + '/' + roleId)
    },
}
