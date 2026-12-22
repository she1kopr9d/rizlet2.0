import type { PaginationMeta } from '../contracts'
import { get_auth_client } from '../../services/_token_service'

export type Language = { code: string; name: string; native_name: string }
export type Tag = { slug: string; name: string }
export type Deck = {
    deck_id: number
    creator_id: number
    owner_id: number
    title: string
    source_code: string
    target_code: string
    is_public: boolean
}
export type DeckDetails = {
    cards_meta: PaginationMeta
    deck: Deck
    tags: Tag[]
    subscriber_count: number
    cards: { card_id: number; position: number; term: string | null; translation: string | null }[]
}
export type Stats = {
    exam_streak: number
    max_exam_streak: number
    day_streak: number
    max_day_streak: number
    skips_left: number
    last_activity_date: string | null
}
export type Settings = {
    avg_time_sec: string
    time_factor: string
    iterations: number
    pass_threshold: string
}
type Module = { module_id: number; title: string; position: number; iterations: number }
export type Learner = {
    modules_meta: PaginationMeta
    sessions_meta: PaginationMeta
    progress_meta: PaginationMeta
    stats: Stats
    settings: Settings
    modules: Module[]
    sessions: {
        session_id: number
        lesson_id: number | null
        exam_module_id: number | null
        started_at: string
        finished_at: string | null
        passed: boolean | null
    }[]
    progress: { block_id: number; state: string; current_weight: string; due_date: string | null }[]
}
export type ModuleDetails = {
    lessons_meta: PaginationMeta
    module: Module
    exam: { pass_threshold: string } | null
    decks: { deck_id: number }[]
    lessons: { lesson_id: number; position: number }[]
    tasks: { lesson_id: number; block_id: number; position: number }[]
}
export type Answer = {
    sequence_no: number
    block_id: number
    response_text: string | null
    elapsed_sec: string
    is_correct: boolean
    quality: string
}

export async function adminGet<T>(
    path: string,
    signal: AbortSignal,
    params?: Record<string, number>,
) {
    return (await get_auth_client()).get<T>('/admin' + path, { signal, params })
}
export async function adminWrite<T = void>(method: 'post' | 'put', path: string, body?: unknown) {
    return (await get_auth_client())[method]<T>('/admin' + path, body)
}
export async function adminDelete(path: string) {
    return (await get_auth_client()).delete<void>('/admin' + path)
}
export async function deckPage(page: number, signal: AbortSignal) {
    return (await get_auth_client()).getPage<Deck>('/admin/decks', { page, per_page: 15 }, signal)
}

export async function answerPage(id: number, page: number, signal: AbortSignal) {
    return (await get_auth_client()).getPage<Answer>(
        `/admin/learning/sessions/${id}/answers`,
        { page, per_page: 20 },
        signal,
    )
}
