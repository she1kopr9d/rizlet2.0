import { get_auth_client } from "../../services/_token_service";

export interface LogoutRequest{
    refresh_token: string;
}

export async function logout_api(data: LogoutRequest){
    const auth_api = await get_auth_client();
    await auth_api.post("/auth/logout", data);
}