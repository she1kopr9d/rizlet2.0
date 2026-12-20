import { get_auth_client } from "../../services/_token_service";

export interface MeResponse{
    id: number;
    username: string;
    display_name: string;
    avatar_asset_id: number | null;
    email: string;
    roles: Array<string>;
    permissions: Array<string>;
}

export async function me_api(signal?: AbortSignal): Promise<MeResponse>{
    const auth_api = await get_auth_client();
    return await auth_api.get<MeResponse>("/auth/me", { signal });
}