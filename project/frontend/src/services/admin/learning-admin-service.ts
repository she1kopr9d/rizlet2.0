import {
    adminGet,
    adminWrite,
    type Learner,
    type Answer,
    type ModuleDetails,
    type Settings,
} from '../../api/admin/education'

export type { Answer, ModuleDetails } from '../../api/admin/education'

export function getLearner(id: string, signal: AbortSignal) {
    return adminGet<Learner>(`/learning/users/${id}`, signal)
}

export function saveStats(id: string, input: Record<string, number | string | null>) {
    return adminWrite('put', `/learning/users/${id}/stats`, input)
}

export function saveSettings(id: string, input: Settings) {
    return adminWrite('put', `/learning/users/${id}/settings`, input)
}

export function getModule(id: number, signal: AbortSignal) {
    return adminGet<ModuleDetails>(`/learning/modules/${id}`, signal)
}

export function getAnswers(id: number, page: number, signal: AbortSignal) {
    return adminGet<Answer[]>(`/learning/sessions/${id}/answers?per_page=20&page=${page}`, signal)
}
