import type { PaginationParams } from './contracts'
import { env } from '../config/env'
import { get_auth_client } from '../services/_token_service'
import { base_api } from './base'

export interface PublicProfile {
    username: string
    display_name: string
    avatar_asset_id: number | null
    created_at: string
    public_deck_count: number
    public_card_count: number
    day_streak: number
}

export interface PublicDeck {
    deck_id: number
    title: string
    source_code: string
    target_code: string
    card_count: number
    tags: string
}

export interface ActivityDay {
    date: string
    sessions: number
    passed_exams: number
}
export interface ActivitySummary {
    day_streak: number
    skips_left: number
    monthly_skips: number
    days: ActivityDay[]
    max_day_streak: number
}

export function get_public_profile(username: string): Promise<PublicProfile> {
    return base_api.get<PublicProfile>(`/profiles/${encodeURIComponent(username)}`)
}

export function get_public_decks(username: string, params: PaginationParams, signal?: AbortSignal) {
    return base_api.getPage<PublicDeck>(
        `/profiles/${encodeURIComponent(username)}/decks`,
        params,
        signal,
    )
}

export async function get_own_activity(): Promise<ActivitySummary> {
    const client = await get_auth_client()
    return client.get<ActivitySummary>('/profiles/me/activity')
}

export function get_public_activity(username: string): Promise<ActivityDay[]> {
    return base_api.get<ActivityDay[]>(`/profiles/${encodeURIComponent(username)}/activity`)
}

export function avatarUrl(id: number | null) {
    return id === null ? undefined : `${env.apiUrl}/profiles/avatars/${id}`
}

export async function changeAvatar(file: File | null) {
    const client = await get_auth_client()
    if (!file) {
        await client.delete<void>('/auth/me/avatar')
        return null
    }
    const result = await client.put<{ avatar_asset_id: number }>('/auth/me/avatar', file, {
        headers: { 'Content-Type': file.type },
    })
    return result.avatar_asset_id
}
