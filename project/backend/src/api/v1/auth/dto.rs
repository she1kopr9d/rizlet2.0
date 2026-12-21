use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct RegisterPayload {
    pub username: String,
    pub email: String,
    pub password: String,
    pub consent: bool,
}

#[derive(Deserialize)]
pub struct PasswordResetRequestPayload {
    pub email: String,
}

#[derive(Deserialize)]
pub struct PasswordResetPayload {
    pub token: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct ResendPayload {
    pub email: String,
}

#[derive(Deserialize)]
pub struct LoginPayload {
    pub identifier: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub challenge_token: String,
}

#[derive(Deserialize)]
pub struct Verify2faPayload {
    pub challenge_token: String,
    pub code: String,
}

#[derive(Deserialize)]
pub struct RefreshPayload {
    pub refresh_token: String,
}

#[derive(Deserialize)]
pub struct LogoutPayload {
    pub refresh_token: String,
}

#[derive(Serialize)]
pub struct TokenPairResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub token_type: &'static str,
}

#[derive(Serialize)]
pub struct MessageResponse {
    pub message: String,
}

#[derive(Serialize)]
pub struct MeResponse {
    pub id: u64,
    pub display_name: String,
    pub avatar_asset_id: Option<u64>,
    pub username: String,
    pub email: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

#[derive(Serialize)]
pub struct SessionResponse {
    pub id: u64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub current: bool,
}
