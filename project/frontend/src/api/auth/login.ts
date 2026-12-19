import { base_api } from "../base";


export interface LoginRequest{
    identifier: string;
    password: string;
}

export interface LoginResponse{
    challenge_token: string;
}

export async function login_api(data: LoginRequest): Promise<LoginResponse>{
    return await base_api.post<LoginResponse>("/auth/login", data);
}