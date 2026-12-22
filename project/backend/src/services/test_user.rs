use crate::{
    repositories::test_user::{self as repo, TEST_DECK_TITLES, TEST_EMAIL, TEST_USERNAME},
    services::{error::ServiceError, password},
    state::AppState,
};
use rand::RngCore;
use uuid::Uuid;

pub struct TestUserCredentials {
    pub username: &'static str,
    pub email: &'static str,
    pub password: String,
    pub deck_titles: [&'static str; 4],
    pub cards_per_deck: usize,
}

pub async fn status(state: &AppState) -> Result<(bool, usize, usize, usize), ServiceError> {
    repo::status(&state.db).await
}

pub async fn reset(state: &AppState) -> Result<TestUserCredentials, ServiceError> {
    let raw_password = Uuid::new_v4().simple().to_string();
    let password_hash = password::hash(&raw_password)?;
    let mut tx = state.db.begin().await?;

    let user_id = repo::ensure_account(&mut tx, &password_hash).await?;
    invalidate_login_challenges(state, user_id).await?;
    repo::reset_data(&mut tx, user_id).await?;
    tx.commit().await?;

    tracing::info!(user_id, "Test user reset by administrator");
    Ok(TestUserCredentials {
        username: TEST_USERNAME,
        email: TEST_EMAIL,
        password: raw_password,
        deck_titles: TEST_DECK_TITLES,
        cards_per_deck: 5,
    })
}

pub async fn delete_test_user(state: &AppState) -> Result<bool, ServiceError> {
    let mut tx = state.db.begin().await?;
    let Some(user_id) = repo::lock_for_deletion(&mut tx).await? else {
        return Ok(false);
    };
    invalidate_login_challenges(state, user_id).await?;
    repo::delete_data(&mut tx, user_id).await?;
    tx.commit().await?;
    tracing::info!(user_id, "Administrator deleted test user and test data");
    Ok(true)
}

pub fn is_test_user(username: &str, email: &str) -> bool {
    username == TEST_USERNAME && email == TEST_EMAIL
}

pub fn challenge_key(user_id: u64) -> String {
    format!("test_user_2fa_challenge:{user_id}")
}

async fn invalidate_login_challenges(state: &AppState, user_id: u64) -> Result<(), ServiceError> {
    let key = challenge_key(user_id);
    if let Some(challenge) = state
        .cache
        .get(&key)
        .await
        .map_err(|error| ServiceError::Internal(error.to_string()))?
    {
        state
            .cache
            .delete(&format!("2fa:{challenge}"))
            .await
            .map_err(|error| ServiceError::Internal(error.to_string()))?;
        state
            .cache
            .delete(&format!("2fa_code:{challenge}"))
            .await
            .map_err(|error| ServiceError::Internal(error.to_string()))?;
    }
    state
        .cache
        .delete(&key)
        .await
        .map_err(|error| ServiceError::Internal(error.to_string()))?;
    state
        .cache
        .delete(&format!("test_user_next_code:{user_id}"))
        .await
        .map_err(|error| ServiceError::Internal(error.to_string()))?;
    Ok(())
}

pub async fn issue_code(state: &AppState) -> Result<String, ServiceError> {
    let user_id = repo::account_id(&state.db).await?;
    let Some(user_id) = user_id else {
        return Err(ServiceError::Conflict(
            "Сначала создайте тестового пользователя",
        ));
    };
    invalidate_login_challenges(state, user_id).await?;
    let mut random = [0u8; 4];
    rand::thread_rng().fill_bytes(&mut random);
    let number = u32::from_be_bytes(random) % 1_000_000;
    let code = format!("{number:06}");
    state
        .cache
        .set(
            &format!("test_user_next_code:{user_id}"),
            &code,
            std::time::Duration::from_secs(600),
        )
        .await
        .map_err(|error| ServiceError::Internal(error.to_string()))?;
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::{TEST_EMAIL, TEST_USERNAME, is_test_user};

    #[test]
    fn test_authentication_scope_matches_only_the_reserved_account() {
        assert!(is_test_user(TEST_USERNAME, TEST_EMAIL));
        assert!(!is_test_user("test-user", "someone@example.com"));
        assert!(!is_test_user("another-user", TEST_EMAIL));
    }
}
