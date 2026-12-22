import { base_api } from '../base'

export async function request_password_reset(email: string): Promise<{ message: string }> {
    return base_api.post('/auth/password-reset/request', { email })
}

export async function confirm_password_reset(
    token: string,
    password: string,
): Promise<{ message: string }> {
    return base_api.post('/auth/password-reset/confirm', { token, password })
}
