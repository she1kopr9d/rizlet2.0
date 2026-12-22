import type { PaginationParams } from '../../api/contracts'
import { get_auth_client } from '../_token_service'
import { adminGet } from '../../api/admin/education'

export type Period = 7 | 30 | 90
export type Daily = {
    date: string
    answers: number
    correct: number
    average_answer_seconds: number | null
    correct_answer_seconds?: number | null
    incorrect_answer_seconds?: number | null
    average_weight_used?: number | null
    active_users?: number
    sessions?: number
}
type Overview = {
    period_days: number
    users_total: number
    users_active: number
    users_new: number
    answers_total: number
    sessions_total: number
    accuracy_percent: number
    average_answer_seconds: number
    correct_answer_seconds: number
    incorrect_answer_seconds: number
    average_weight_used: number
    decks_total: number
    cards_total: number
    daily: Daily[]
}
export type UserSummary = {
    id: number
    username: string
    display_name: string
    created_at: string
    answers: number
    correct: number
    sessions: number
    average_answer_seconds: number | null
    correct_answer_seconds: number | null
    incorrect_answer_seconds: number | null
    average_weight_used: number | null
    last_activity_at: string | null
}
type UserDetail = {
    difficult_cards_meta: import('../../api/contracts').PaginationMeta
    user: UserSummary
    period_days: number
    daily: Daily[]
    difficult_cards: {
        card_id: number
        label: string
        attempts: number
        errors: number
        average_answer_seconds: number | null
    }[]
}
type ResearchDaily = {
    date: string
    lessons: number
    sessions: number
    passed_exams: number
    answers: number
    correct: number
    average_answer_seconds: number | null
    average_weight_used: number | null
    average_quality: number | null
}
type ResearchUser = {
    user_id: number
    username: string
    lessons: number
    sessions: number
    answers: number
    correct: number
    average_weight_used: number | null
    average_answer_seconds: number | null
    average_quality: number | null
}
type ResearchAnswer = {
    answered_at: string
    elapsed_seconds: number
    weight: number
    quality: number
    is_correct: boolean
}
export type Research = {
    period_days: number
    daily: ResearchDaily[]
    users: ResearchUser[]
    answer_points: ResearchAnswer[]
}

export async function listUsers(days: Period, pagination: PaginationParams, signal?: AbortSignal) {
    const client = await get_auth_client()
    return client.getPage<UserSummary>(
        '/admin/analytics/users',
        {
            page: pagination.page ?? 1,
            per_page: pagination.per_page ?? 20,
            days,
        },
        signal,
    )
}

export function loadOverview(days: Period, signal: AbortSignal) {
    return adminGet<Overview>(`/analytics/overview?days=${days}`, signal)
}

export function loadResearch(days: Period, signal: AbortSignal) {
    return adminGet<Research>(`/analytics/research?days=${days}`, signal)
}

export function loadUser(id: string, days: Period, page: number, signal: AbortSignal) {
    return adminGet<UserDetail>(`/analytics/users/${id}?days=${days}&page=${page}`, signal)
}
