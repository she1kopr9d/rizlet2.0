import type { PaginationParams } from '../contracts'
import { get_auth_client } from '../../services/_token_service'

export interface UserSession {
    id: number
    created_at: string
    expires_at: string
    current: boolean
}

export async function list_sessions(params: PaginationParams, signal?: AbortSignal) {
    const client = await get_auth_client()
    return client.getPage<UserSession>('/auth/sessions', params, signal)
}

export async function revoke_session(sessionId: number): Promise<void> {
    const client = await get_auth_client()
    await client.delete<void>(`/auth/sessions/${sessionId}`)
}
