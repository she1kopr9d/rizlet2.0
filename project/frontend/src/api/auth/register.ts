import { base_api } from "../base";

export interface RegisterRequest{
    username: string;
    email: string;
    password: string;
    consent: boolean;
}

export interface RegisterResponse{
    message: string;
}

export async function register_api(data: RegisterRequest): Promise<RegisterResponse>{
    return await base_api.post<RegisterResponse>("/auth/register", data);
}
