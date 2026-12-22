import {
    adminGet,
    adminWrite,
    type Learner,
    answerPage,
    type ModuleDetails,
    type Settings,
} from '../../api/admin/education'

export type { Answer, ModuleDetails } from '../../api/admin/education'

export function getLearner(
    id: string,
    signal: AbortSignal,
    pages: { modules_page: number; sessions_page: number; progress_page: number },
) {
    return adminGet<Learner>(`/learning/users/${id}`, signal, pages)
}

export function saveStats(id: string, input: Record<string, number | string | null>) {
    return adminWrite('put', `/learning/users/${id}/stats`, input)
}

export function saveSettings(id: string, input: Settings) {
    return adminWrite('put', `/learning/users/${id}/settings`, input)
}

export function getModule(id: number, page: number, signal: AbortSignal) {
    return adminGet<ModuleDetails>(`/learning/modules/${id}?page=${page}`, signal)
}

export function getAnswers(id: number, page: number, signal: AbortSignal) {
    return answerPage(id, page, signal)
}
