import type { PaginationParams } from '../contracts'
import { get_auth_client } from '../../services/_token_service'

export interface AdminUser {
    id: number
    username: string
    display_name: string
    avatar_asset_id: number | null
    email: string
    created_at: string
}

const endpoint = '/admin/users'
export const usersApi = {
    async list(query: string, page: PaginationParams, signal?: AbortSignal) {
        return (await get_auth_client()).getPage<AdminUser>(endpoint, { ...page, q: query }, signal)
    },
    async get(id: number, signal: AbortSignal) {
        return (await get_auth_client()).get<AdminUser>(endpoint + '/' + id, { signal })
    },
    async updateEmail(id: number, email: string) {
        return (await get_auth_client()).patch<AdminUser>(endpoint + '/' + id, { email })
    },
    async delete(id: number) {
        return (await get_auth_client()).delete<void>(endpoint + '/' + id)
    },
}
