import { base_api } from "../base";


export interface Verify2FARequest{
    challenge_token: string;
    code: string;
}

export interface Verify2FAResponse{
    access_token: string,
    refresh_token: string,
    expires_in: number,
    token_type: string,
}

export async function verify_2fa_api(data: Verify2FARequest): Promise<Verify2FAResponse>{
    return await base_api.post<Verify2FAResponse>("/auth/verify-2fa", data);
}