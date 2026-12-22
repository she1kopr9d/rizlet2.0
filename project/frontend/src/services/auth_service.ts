import type { MeResponse } from '../api/auth/me'
import { register_api } from '../api/auth/register'
import { resend_verification_api } from '../api/auth/resend_verification'
import { verify_email_api } from '../api/auth/verify_email'
import { login_api } from '../api/auth/login'
import { me_api } from '../api/auth/me'
import { localStorageAdapter } from '../utils/storage/adapters'
import { env } from '../config/env'
import { login } from './_token_service'
import { logout } from './_token_service'

export async function register_request(
    username: string,
    email: string,
    password: string,
    consent: boolean,
) {
    await register_api({
        username: username,
        email: email,
        password: password,
        consent: consent,
    })
}

export async function resend_verification_request(email: string) {
    await resend_verification_api({ email: email })
}

export async function confirm_email_request(token: string) {
    await verify_email_api({ token: token })
}

export async function login_request(identifier: string, password: string) {
    const data = await login_api({
        identifier: identifier,
        password: password,
    })
    localStorageAdapter.setItem(env.CHALLENGE_TOKEN, data.challenge_token)
}

export async function me_request(signal?: AbortSignal): Promise<MeResponse> {
    return me_api(signal)
}

export async function verify_2fa_request(code: string) {
    const challenge_token = localStorageAdapter.getItem(env.CHALLENGE_TOKEN)
    if (challenge_token !== null) {
        await login(code, challenge_token)
    }
}

export async function logout_request() {
    await logout()
}

export { is_authorized } from './_token_service'
export type { MeResponse } from '../api/auth/me'
export { list_sessions, revoke_session, type UserSession } from '../api/auth/sessions'
export { request_password_reset, confirm_password_reset } from '../api/auth/password_reset'
