import { base_api } from "../base";

export interface VerifyEmailRequest{
    token: string;
}

export interface VerifyEmailResponse{
    message: string;
}

export async function verify_email_api(data: VerifyEmailRequest): Promise<VerifyEmailResponse>{
    return await base_api.get<VerifyEmailResponse>("/auth/verify-email", 
        { 
            params: 
            { token: data.token} 
        }
    );
}