import { base_api } from "../base";

export interface RefreshRequest{
    refresh_token: string;
}

export interface RefreshResponse{
    access_token: string,
    refresh_token: string,
    expires_in: number,
    token_type: string,
}

export async function refresh_api(data: RefreshRequest): Promise<RefreshResponse>{
    return await base_api.post<RefreshResponse>("/auth/refresh", data);
}