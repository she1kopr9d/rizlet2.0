use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use std::time::Duration as StdDuration;
use uuid::Uuid;

use crate::email::{ConfirmationEmail, PasswordResetEmail, TwoFactorEmail};
use crate::models::user::User;
use crate::repositories::{refresh_token_repo, user_repo};
use crate::services::{error::ServiceError, jwt, password, tokens};
use crate::state::AppState;

const CONFIRM_TTL: StdDuration = StdDuration::from_secs(24 * 3600);
const TWO_FA_TTL: StdDuration = StdDuration::from_secs(600);
const PASSWORD_RESET_TTL: StdDuration = StdDuration::from_secs(30 * 60);
const PASSWORD_RESET_COOLDOWN: StdDuration = StdDuration::from_secs(60);
const PRIVACY_POLICY_VERSION: &str = "1.0";

#[derive(Serialize, Deserialize)]
struct PendingRegistration {
    username: String,
    email: String,
    password_hash: String,
    consented_at: chrono::DateTime<Utc>,
}

fn pending_reg_key(token: &str) -> String {
    format!("pending_reg:{token}")
}

fn pending_email_key(email: &str) -> String {
    format!("pending_email:{email}")
}

fn pending_username_key(username: &str) -> String {
    format!("pending_username:{username}")
}

async fn cleanup_pending(state: &AppState, token: &str, p: &PendingRegistration) {
    state.cache.delete(&pending_reg_key(token)).await.ok();
    state.cache.delete(&pending_email_key(&p.email)).await.ok();
    state
        .cache
        .delete(&pending_username_key(&p.username))
        .await
        .ok();
}

fn app_base_url() -> String {
    std::env::var("APP_BASE_URL").unwrap_or_else(|_| "http://localhost:5173".into())
}

pub async fn register(
    state: &AppState,
    username: &str,
    email: &str,
    raw_password: &str,
    consent: bool,
) -> Result<(), ServiceError> {
    if !consent {
        return Err(ServiceError::Validation(
            "Для регистрации необходимо согласие на обработку персональных данных".into(),
        ));
    }
    if username.len() < 3 || username.len() > 50 {
        return Err(ServiceError::Validation("username: 3-50 символов".into()));
    }
    if email.len() > 254 || !email.contains('@') {
        return Err(ServiceError::Validation("email невалиден".into()));
    }
    if raw_password.len() < 8 {
        return Err(ServiceError::Validation(
            "password: минимум 8 символов".into(),
        ));
    }

    if user_repo::find_by_username(&state.db, username)
        .await?
        .is_some()
    {
        return Err(ServiceError::Conflict("username занят"));
    }
    if user_repo::find_by_email(&state.db, email).await?.is_some() {
        return Err(ServiceError::Conflict("email занят"));
    }

    if state
        .cache
        .exists(&pending_email_key(email))
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
    {
        return Err(ServiceError::Conflict(
            "Регистрация с этим email уже в процессе",
        ));
    }
    if state
        .cache
        .exists(&pending_username_key(username))
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
    {
        return Err(ServiceError::Conflict(
            "Регистрация с этим username уже в процессе",
        ));
    }

    let password_hash = password::hash(raw_password)?;
    let token = Uuid::new_v4().to_string();

    let pending = PendingRegistration {
        username: username.to_string(),
        email: email.to_string(),
        password_hash,
        consented_at: Utc::now(),
    };
    let json =
        serde_json::to_string(&pending).map_err(|e| ServiceError::Internal(e.to_string()))?;

    state
        .cache
        .set(&pending_reg_key(&token), &json, CONFIRM_TTL)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;
    state
        .cache
        .set(&pending_email_key(email), &token, CONFIRM_TTL)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;
    state
        .cache
        .set(&pending_username_key(username), &token, CONFIRM_TTL)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    let url = format!("{}/verify-email?token={token}", app_base_url());

    #[cfg(debug_assertions)]
    tracing::debug!(url = %url, "Confirmation URL (dev)");

    state
        .mailer
        .send(&ConfirmationEmail {
            to: email,
            username,
            confirmation_url: &url,
        })
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    Ok(())
}

pub async fn verify_email(state: &AppState, token: &str) -> Result<User, ServiceError> {
    let pending_json = state
        .cache
        .get(&pending_reg_key(token))
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
        .ok_or(ServiceError::Validation(
            "Токен недействителен или истёк".into(),
        ))?;

    let pending: PendingRegistration =
        serde_json::from_str(&pending_json).map_err(|e| ServiceError::Internal(e.to_string()))?;

    let user = match user_repo::insert(
        &state.db,
        &pending.username,
        &pending.email,
        &pending.password_hash,
    )
    .await
    {
        Ok(u) => u,
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            cleanup_pending(state, token, &pending).await;
            return Err(ServiceError::Conflict("username или email уже занят"));
        }
        Err(e) => return Err(ServiceError::Internal(e.to_string())),
    };

    user_repo::record_registration_consent(
        &state.db,
        user.id,
        PRIVACY_POLICY_VERSION,
        pending.consented_at,
    )
    .await?;

    match crate::repositories::rbac_repo::find_role_by_name(&state.db, "Пользователь").await
    {
        Ok(Some(role)) => {
            if let Err(e) =
                crate::repositories::rbac_repo::assign_role(&state.db, user.id, role.id).await
            {
                tracing::warn!(
                    ?e,
                    user_id = user.id,
                    "Не удалось назначить роль 'Пользователь'"
                );
            }
        }
        Ok(None) => tracing::warn!("Роль 'Пользователь' не найдена в БД"),
        Err(e) => tracing::warn!(?e, "Ошибка поиска роли 'Пользователь'"),
    }

    cleanup_pending(state, token, &pending).await;
    Ok(user)
}

pub async fn request_password_reset(state: &AppState, email: &str) -> Result<(), ServiceError> {
    if email.len() > 254 || !email.contains('@') {
        return Err(ServiceError::Validation("Укажите корректный email".into()));
    }
    let normalized = email.trim().to_ascii_lowercase();
    let cooldown_key = format!("password_reset_cooldown:{normalized}");
    if state
        .cache
        .exists(&cooldown_key)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
    {
        return Ok(());
    }
    state
        .cache
        .set(&cooldown_key, "1", PASSWORD_RESET_COOLDOWN)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    let Some(user) = user_repo::find_by_email(&state.db, &normalized).await? else {
        return Ok(());
    };
    let token = Uuid::new_v4().to_string();
    let token_hash = tokens::hash_one_time_token(&token);
    let reset_key = format!("password_reset:{}", hex::encode(token_hash));
    state
        .cache
        .set(&reset_key, &user.id.to_string(), PASSWORD_RESET_TTL)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;
    let url = format!("{}/reset-password?token={token}", app_base_url());
    state
        .mailer
        .send(&PasswordResetEmail {
            to: &user.email,
            reset_url: &url,
        })
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;
    Ok(())
}

pub async fn reset_password(
    state: &AppState,
    token: &str,
    new_password: &str,
) -> Result<(), ServiceError> {
    if token.is_empty() || token.len() > 128 {
        return Err(ServiceError::Validation(
            "Ссылка для сброса пароля недействительна или истекла".into(),
        ));
    }
    if new_password.chars().count() < 8 || new_password.chars().count() > 256 {
        return Err(ServiceError::Validation(
            "Пароль должен содержать от 8 до 256 символов".into(),
        ));
    }
    let token_hash = tokens::hash_one_time_token(token);
    let reset_key = format!("password_reset:{}", hex::encode(token_hash));
    let user_id = state
        .cache
        .get(&reset_key)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
        .ok_or(ServiceError::Validation(
            "Ссылка для сброса пароля недействительна или истекла".into(),
        ))?
        .parse::<u64>()
        .map_err(|_| ServiceError::Internal("Некорректный токен сброса пароля".into()))?;
    let user = user_repo::find_by_id(&state.db, user_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if password::verify(new_password, &user.password_hash)? {
        return Err(ServiceError::Validation(
            "Новый пароль должен отличаться от текущего".into(),
        ));
    }
    let password_hash = password::hash(new_password)?;
    user_repo::update_password(&state.db, user_id, &password_hash).await?;
    state
        .cache
        .delete(&reset_key)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;
    Ok(())
}

pub async fn resend_verification(state: &AppState, email: &str) -> Result<(), ServiceError> {
    let token = state
        .cache
        .get(&pending_email_key(email))
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
        .ok_or(ServiceError::NotFound)?;

    let rl_key = format!("resend:{email}");
    if state
        .cache
        .exists(&rl_key)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
    {
        return Err(ServiceError::TooManyRequests);
    }
    state
        .cache
        .set(&rl_key, "1", StdDuration::from_secs(60))
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    let pending_json = state
        .cache
        .get(&pending_reg_key(&token))
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
        .ok_or(ServiceError::NotFound)?;
    let pending: PendingRegistration =
        serde_json::from_str(&pending_json).map_err(|e| ServiceError::Internal(e.to_string()))?;

    let url = format!("{}/verify-email?token={token}", app_base_url());

    state
        .mailer
        .send(&ConfirmationEmail {
            to: &pending.email,
            username: &pending.username,
            confirmation_url: &url,
        })
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    Ok(())
}

pub async fn login(
    state: &AppState,
    identifier: &str,
    password_plain: &str,
) -> Result<String, ServiceError> {
    let user = match user_repo::find_by_username(&state.db, identifier).await? {
        Some(u) => u,
        None => user_repo::find_by_email(&state.db, identifier)
            .await?
            .ok_or(ServiceError::Unauthorized)?,
    };

    if !password::verify(password_plain, &user.password_hash)? {
        return Err(ServiceError::Unauthorized);
    }

    let challenge = Uuid::new_v4().to_string();
    let is_test_user = crate::services::test_user::is_test_user(&user.username, &user.email);
    let code = if is_test_user {
        let next_code_key = format!("test_user_next_code:{}", user.id);
        let code = state
            .cache
            .get(&next_code_key)
            .await
            .map_err(|error| ServiceError::Internal(error.to_string()))?
            .ok_or(ServiceError::Conflict(
                "Администратор должен создать одноразовый код в разделе «Тестирование»",
            ))?;
        state
            .cache
            .delete(&next_code_key)
            .await
            .map_err(|error| ServiceError::Internal(error.to_string()))?;
        code
    } else {
        format!("{:06}", rand::random::<u32>() % 1_000_000)
    };

    state
        .cache
        .set(
            &format!("2fa:{challenge}"),
            &user.id.to_string(),
            TWO_FA_TTL,
        )
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;
    state
        .cache
        .set(&format!("2fa_code:{challenge}"), &code, TWO_FA_TTL)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    if is_test_user {
        state
            .cache
            .set(
                &crate::services::test_user::challenge_key(user.id),
                &challenge,
                TWO_FA_TTL,
            )
            .await
            .map_err(|e| ServiceError::Internal(e.to_string()))?;
        return Ok(challenge);
    }

    #[cfg(debug_assertions)]
    tracing::debug!(code = %code, challenge = %challenge, "2FA (dev)");

    state
        .mailer
        .send(&TwoFactorEmail {
            to: &user.email,
            username: &user.username,
            code: &code,
            expires_in_minutes: 10,
        })
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?;

    Ok(challenge)
}

pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
}

pub async fn verify_2fa(
    state: &AppState,
    challenge: &str,
    code_input: &str,
) -> Result<TokenPair, ServiceError> {
    let code_key = format!("2fa_code:{challenge}");
    let stored_code = state
        .cache
        .get(&code_key)
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
        .ok_or(ServiceError::Unauthorized)?;

    if stored_code != code_input {
        return Err(ServiceError::Unauthorized);
    }

    let user_id_str = state
        .cache
        .get(&format!("2fa:{challenge}"))
        .await
        .map_err(|e| ServiceError::Internal(e.to_string()))?
        .ok_or(ServiceError::Unauthorized)?;
    let user_id: u64 = user_id_str
        .parse()
        .map_err(|_| ServiceError::Internal("bad user_id".into()))?;

    state.cache.delete(&code_key).await.ok();
    state.cache.delete(&format!("2fa:{challenge}")).await.ok();

    let refresh = tokens::generate_refresh();
    let refresh_hash = tokens::hash_refresh(&refresh);

    let expires_at = Utc::now() + Duration::days(state.config.jwt.refresh_ttl_days as i64);
    let session_id =
        refresh_token_repo::insert(&state.db, &refresh_hash, user_id, expires_at).await?;
    let access = jwt::encode_access(
        user_id,
        session_id,
        &state.config.jwt.secret,
        state.config.jwt.access_ttl_secs,
    )?;

    Ok(TokenPair {
        access_token: access,
        refresh_token: refresh,
        expires_in: state.config.jwt.access_ttl_secs,
    })
}

pub async fn refresh(state: &AppState, refresh_in: &str) -> Result<TokenPair, ServiceError> {
    let hash = tokens::hash_refresh(refresh_in);
    let (user_id, _exp) = refresh_token_repo::find_active(&state.db, &hash)
        .await?
        .ok_or(ServiceError::Unauthorized)?;

    refresh_token_repo::revoke(&state.db, &hash).await?;

    let new_refresh = tokens::generate_refresh();
    let new_hash = tokens::hash_refresh(&new_refresh);
    let expires_at = Utc::now() + Duration::days(state.config.jwt.refresh_ttl_days as i64);
    let session_id = refresh_token_repo::insert(&state.db, &new_hash, user_id, expires_at).await?;
    let access = jwt::encode_access(
        user_id,
        session_id,
        &state.config.jwt.secret,
        state.config.jwt.access_ttl_secs,
    )?;

    Ok(TokenPair {
        access_token: access,
        refresh_token: new_refresh,
        expires_in: state.config.jwt.access_ttl_secs,
    })
}

pub async fn logout(state: &AppState, refresh_in: &str) -> Result<(), ServiceError> {
    let hash = tokens::hash_refresh(refresh_in);
    refresh_token_repo::revoke(&state.db, &hash).await?;
    Ok(())
}

pub async fn sessions(
    state: &AppState,
    user_id: u64,
    page: crate::common::pagination::Pagination,
) -> Result<
    crate::common::pagination::Page<crate::models::refresh_token::ActiveRefreshSession>,
    ServiceError,
> {
    Ok(refresh_token_repo::list_active_for_user(&state.db, user_id, page).await?)
}

pub async fn revoke_session(
    state: &AppState,
    user_id: u64,
    session_id: u64,
) -> Result<(), ServiceError> {
    if refresh_token_repo::revoke_session(&state.db, user_id, session_id).await? {
        Ok(())
    } else {
        Err(ServiceError::NotFound)
    }
}

pub async fn me(state: &AppState, user_id: u64) -> Result<User, ServiceError> {
    user_repo::find_by_id(&state.db, user_id)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn authenticate_session(
    state: &AppState,
    token: &str,
) -> Result<(u64, u64), ServiceError> {
    let claims = jwt::decode_access(token, &state.config.jwt.secret)?;
    let id: u64 = claims.sub.parse().map_err(|_| ServiceError::Unauthorized)?;
    let session_id = claims.sid.ok_or(ServiceError::Unauthorized)?;
    if !refresh_token_repo::is_active(&state.db, id, session_id).await? {
        return Err(ServiceError::Unauthorized);
    }
    Ok((id, session_id))
}
