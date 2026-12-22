import { HttpClient } from '../api/client'
import { localStorageAdapter } from '../utils/storage/adapters'
import { env } from '../config/env'
import { refresh_api } from '../api/auth/refresh'
import { verify_2fa_api } from '../api/auth/verify-2fa'
import { logout_api } from '../api/auth/logout'

interface TokenData {
    access_token: string
    refresh_token: string
    expires_in: number
    token_type: string
}

export class UnauthorizedError extends Error {
    constructor(message = 'Not authorized') {
        super(message)
        this.name = 'UnauthorizedError'
        Object.setPrototypeOf(this, UnauthorizedError.prototype)
    }
}

const EXPIRY_BUFFER_MS = 60_000

const RETURN_TO_KEY = 'auth:return_to'
const RETURN_TO_TTL = 10 * 60 * 1000

interface ReturnToRecord {
    path: string
    ts: number
}

async function _update_tokens(data: TokenData) {
    const now = Date.now()
    const expiresAt = now + data.expires_in * 1000 - EXPIRY_BUFFER_MS
    localStorageAdapter.setItem(env.REFRESH_TOKEN, data.refresh_token)
    localStorageAdapter.setItem(env.ACCESS_TOKEN, data.access_token)
    localStorageAdapter.setItem(env.ACCESS_TOKEN_EXPIRES_AT, expiresAt.toString())
}

function clear_tokens() {
    localStorageAdapter.removeItem(env.ACCESS_TOKEN)
    localStorageAdapter.removeItem(env.REFRESH_TOKEN)
    localStorageAdapter.removeItem(env.ACCESS_TOKEN_EXPIRES_AT)
}

function has_refresh_token(): boolean {
    return localStorageAdapter.getItem(env.REFRESH_TOKEN) !== null
}

function has_session_claim(accessToken: string): boolean {
    try {
        const payload = accessToken.split('.')[1]
        if (!payload) return false
        const base64 = payload.replace(/-/g, '+').replace(/_/g, '/')
        const padded = base64 + '='.repeat((4 - (base64.length % 4)) % 4)
        const claims = JSON.parse(window.atob(padded)) as { sid?: unknown }
        return typeof claims.sid === 'number' && Number.isInteger(claims.sid)
    } catch {
        return false
    }
}

function is_access_token_valid(): boolean {
    const accessToken = localStorageAdapter.getItem(env.ACCESS_TOKEN)
    const expiresAtStr = localStorageAdapter.getItem(env.ACCESS_TOKEN_EXPIRES_AT)
    if (!accessToken || !expiresAtStr || !has_session_claim(accessToken)) return false
    const expiresAt = Number(expiresAtStr)
    if (!Number.isFinite(expiresAt)) return false
    return Date.now() < expiresAt
}

function unsafe_auth_client(): HttpClient {
    const access_token = localStorageAdapter.getItem(env.ACCESS_TOKEN)
    return new HttpClient(
        env.apiUrl,
        {
            'Content-Type': 'application/json',
            Authorization: `Bearer ${access_token}`,
        },
        refresh_after_unauthorized,
    )
}

async function refresh_after_unauthorized(): Promise<string | undefined> {
    const refreshToken = localStorageAdapter.getItem(env.REFRESH_TOKEN)
    if (!refreshToken) {
        clear_tokens()
        void go_to_login()
        return undefined
    }
    refreshing ??= refresh_api({ refresh_token: refreshToken })
        .then(_update_tokens)
        .finally(() => {
            refreshing = undefined
        })
    try {
        await refreshing
        return localStorageAdapter.getItem(env.ACCESS_TOKEN) ?? undefined
    } catch {
        clear_tokens()
        void go_to_login()
        return undefined
    }
}

function remember_location(path?: string): void {
    const target = path ?? window.location.pathname + window.location.search + window.location.hash
    if (target === '/login' || target.startsWith('/login?') || target.startsWith('/login#')) {
        return
    }
    const record: ReturnToRecord = { path: target, ts: Date.now() }
    try {
        sessionStorage.setItem(RETURN_TO_KEY, JSON.stringify(record))
    } catch {
        return
    }
}

function go_to_remembered_location(fallback = '/'): boolean {
    let raw: string | null
    try {
        raw = sessionStorage.getItem(RETURN_TO_KEY)
    } catch {
        raw = null
    }
    try {
        sessionStorage.removeItem(RETURN_TO_KEY)
    } catch {
        // The redirect still works when session storage is unavailable.
    }
    const target = raw ? parse_return_to(raw) : null
    const destination = target ?? fallback
    window.location.replace(destination)
    return target !== null
}

function parse_return_to(raw: string): string | null {
    try {
        const rec = JSON.parse(raw) as ReturnToRecord
        if (typeof rec.path !== 'string' || typeof rec.ts !== 'number') return null
        if (Date.now() - rec.ts > RETURN_TO_TTL) return null
        const url = new URL(rec.path, window.location.origin)
        if (url.origin !== window.location.origin) return null
        return url.pathname + url.search + url.hash
    } catch {
        return null
    }
}

function go_to_login(): Promise<never> {
    remember_location()
    window.location.replace('/login')
    return new Promise<never>(() => {})
}

let refreshing: Promise<void> | undefined

export async function get_auth_client(): Promise<HttpClient> {
    if (is_access_token_valid()) {
        return unsafe_auth_client()
    }
    if (!has_refresh_token()) {
        clear_tokens()
        return go_to_login()
    }
    const refreshToken = localStorageAdapter.getItem(env.REFRESH_TOKEN) ?? ''

    refreshing ??= refresh_api({ refresh_token: refreshToken })
        .then(_update_tokens)
        .finally(() => {
            refreshing = undefined
        })
    try {
        await refreshing
    } catch {
        clear_tokens()
        return go_to_login()
    }
    return unsafe_auth_client()
}

export function is_authorized(): boolean {
    if (is_access_token_valid()) return true
    return has_refresh_token()
}

export async function login(code: string, challenge_token: string) {
    let data: TokenData
    try {
        data = await verify_2fa_api({ challenge_token, code })
    } catch {
        throw new UnauthorizedError('Не удалось авторизоваться')
    }
    _update_tokens(data)
    go_to_remembered_location()
}

export async function logout() {
    const refreshToken = localStorageAdapter.getItem(env.REFRESH_TOKEN)
    if (refreshToken) {
        try {
            await logout_api({ refresh_token: refreshToken })
        } catch {
            // Clear the local session even if the server cannot be reached.
        }
    }
    clear_tokens()
}
