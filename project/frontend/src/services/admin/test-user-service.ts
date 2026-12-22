import { adminDelete, adminGet, adminWrite } from '../../api/admin/education'

type TestUserStatus = {
    active: boolean
    deck_count: number
    module_count: number
    due_review_count: number
}
export type TestUserCredentials = {
    username: string
    email: string
    password: string
    deck_titles: string[]
    cards_per_deck: number
}
type TestUserCode = { code: string }

export function loadTestUser(signal: AbortSignal) {
    return adminGet<TestUserStatus>('/test-user', signal)
}

export function resetTestUser() {
    return adminWrite<TestUserCredentials>('post', '/test-user/reset')
}

export function issueTestUserCode() {
    return adminWrite<TestUserCode>('post', '/test-user/2fa-code')
}

export function deleteTestUser() {
    return adminDelete('/test-user')
}
