import { base_api } from '../base'

export interface ResendVerificationRequest {
    email: string
}

export interface ResendVerificationResponse {
    message: string
}

export async function resend_verification_api(
    data: ResendVerificationRequest,
): Promise<ResendVerificationResponse> {
    return await base_api.post<ResendVerificationResponse>('/auth/resend-verification', data)
}
