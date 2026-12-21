use crate::{
    services::{error::ServiceError, password},
    state::AppState,
};
use rand::RngCore;
use sqlx::MySqlPool;
use uuid::Uuid;

pub const TEST_USERNAME: &str = "test-user";
pub const TEST_EMAIL: &str = "test-user@rizlet.invalid";
pub const TEST_DECK_TITLE: &str = "ТЕСТ: базовый словарь";

pub struct TestUserCredentials {
    pub username: &'static str,
    pub email: &'static str,
    pub password: String,
    pub deck_title: &'static str,
    pub card_count: usize,
}

pub async fn status(db: &MySqlPool) -> Result<(bool, usize), ServiceError> {
    let user_id: Option<u64> = sqlx::query_scalar("SELECT user_id FROM users WHERE username=?")
        .bind(TEST_USERNAME)
        .fetch_optional(db)
        .await?;
    let Some(user_id) = user_id else {
        return Ok((false, 0));
    };
    let card_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM cards c JOIN decks d USING(deck_id)
        WHERE d.owner_id=? AND d.title=?",
    )
    .bind(user_id)
    .bind(TEST_DECK_TITLE)
    .fetch_one(db)
    .await?;
    Ok((true, card_count as usize))
}

pub async fn reset(state: &AppState) -> Result<TestUserCredentials, ServiceError> {
    let raw_password = Uuid::new_v4().simple().to_string();
    let password_hash = password::hash(&raw_password)?;
    let mut tx = state.db.begin().await?;

    let existing: Option<(u64, String)> =
        sqlx::query_as("SELECT user_id, email FROM users WHERE username=? FOR UPDATE")
            .bind(TEST_USERNAME)
            .fetch_optional(&mut *tx)
            .await?;
    let user_id = if let Some((id, email)) = existing {
        if email != TEST_EMAIL {
            return Err(ServiceError::Conflict(
                "Логин test-user уже занят другой учётной записью",
            ));
        }
        sqlx::query(
            "UPDATE users SET password_hash=?, display_name=?, avatar_asset_id=NULL WHERE user_id=?",
        )
            .bind(&password_hash)
            .bind("Тестовый пользователь")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        id
    } else {
        let email_owner: Option<u64> =
            sqlx::query_scalar("SELECT user_id FROM users WHERE email=? FOR UPDATE")
                .bind(TEST_EMAIL)
                .fetch_optional(&mut *tx)
                .await?;
        if email_owner.is_some() {
            return Err(ServiceError::Conflict(
                "Тестовый адрес почты уже занят другой учётной записью",
            ));
        }
        sqlx::query("INSERT INTO users(username,email,password_hash,display_name) VALUES (?,?,?,?)")
            .bind(TEST_USERNAME)
            .bind(TEST_EMAIL)
            .bind(&password_hash)
            .bind("Тестовый пользователь")
            .execute(&mut *tx)
            .await?
            .last_insert_id()
    };

    invalidate_login_challenges(state, user_id).await?;

    let role_id: Option<u64> =
        sqlx::query_scalar("SELECT role_id FROM roles WHERE name='Пользователь'")
            .fetch_optional(&mut *tx)
            .await?;
    let role_id = role_id
        .ok_or_else(|| ServiceError::Internal("В базе не найдена роль «Пользователь»".into()))?;
    sqlx::query("DELETE FROM user_roles WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT IGNORE INTO user_roles(role_id,user_id) VALUES (?,?)")
        .bind(role_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query(
        "DELETE a FROM answers a
        JOIN study_sessions ss USING(session_id)
        WHERE ss.user_id=?",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM lesson_completions WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM study_sessions WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "DELETE FROM lesson_tasks WHERE lesson_id IN (
            SELECT lesson.lesson_id FROM lessons lesson
            JOIN modules module USING(module_id) WHERE module.user_id=?
        )",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "DELETE FROM exams WHERE module_id IN (SELECT module_id FROM modules WHERE user_id=?)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "DELETE FROM module_decks WHERE module_id IN (SELECT module_id FROM modules WHERE user_id=?)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "DELETE FROM lessons WHERE module_id IN (SELECT module_id FROM modules WHERE user_id=?)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM modules WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM block_progress WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM deck_subscriptions WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    remove_unused_private_decks(&mut tx, user_id).await?;
    sqlx::query("DELETE FROM refresh_tokens WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE user_stats SET exam_streak=0,max_exam_streak=0,day_streak=0,
            max_day_streak=0,skips_left=3,last_activity_date=NULL WHERE user_id=?",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE learning_settings SET avg_time_sec=20,time_factor=9,iterations=6,
            pass_threshold=0.8 WHERE user_id=?",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    ensure_demo_deck(&mut tx, user_id).await?;
    tx.commit().await?;

    tracing::info!(user_id, "Test user reset by administrator");
    Ok(TestUserCredentials {
        username: TEST_USERNAME,
        email: TEST_EMAIL,
        password: raw_password,
        deck_title: TEST_DECK_TITLE,
        card_count: 5,
    })
}

async fn ensure_demo_deck(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: u64,
) -> Result<(), ServiceError> {
    let deck_ids: Vec<u64> =
        sqlx::query_scalar("SELECT deck_id FROM decks WHERE owner_id=? AND title=? FOR UPDATE")
            .bind(user_id)
            .bind(TEST_DECK_TITLE)
            .fetch_all(&mut **tx)
            .await?;
    if deck_ids.len() > 1 {
        return Err(ServiceError::Conflict(
            "Найдено несколько тестовых словарей; удалите лишний вручную",
        ));
    }
    if let Some(deck_id) = deck_ids.first() {
        let (cards, blocks, creator_id, source_code, target_code, is_public): (
            i64,
            i64,
            u64,
            String,
            String,
            bool,
        ) = sqlx::query_as(
            "SELECT COUNT(DISTINCT card.card_id), COUNT(block.block_id),
                deck.creator_id, deck.source_code, deck.target_code, deck.is_public
            FROM decks deck
            LEFT JOIN cards card USING(deck_id)
            LEFT JOIN blocks block USING(card_id)
            WHERE deck.deck_id=? GROUP BY deck.deck_id",
        )
        .bind(deck_id)
        .fetch_one(&mut **tx)
        .await?;
        if cards != 5
            || blocks != 10
            || creator_id != user_id
            || source_code != "it"
            || target_code != "ru"
            || is_public
        {
            return Err(ServiceError::Conflict(
                "Тестовый словарь изменён. Верните в нём пять карточек с двумя блоками или удалите словарь",
            ));
        }
        return Ok(());
    }

    let deck_id = sqlx::query(
        "INSERT INTO decks(creator_id,owner_id,source_code,target_code,title,is_public)
        VALUES (?,?,'it','ru',?,0)",
    )
    .bind(user_id)
    .bind(user_id)
    .bind(TEST_DECK_TITLE)
    .execute(&mut **tx)
    .await?
    .last_insert_id();
    let words = [
        ("mela", "яблоко"),
        ("casa", "дом"),
        ("libro", "книга"),
        ("acqua", "вода"),
        ("fiore", "цветок"),
    ];
    for (index, (term, translation)) in words.into_iter().enumerate() {
        let card_id = sqlx::query("INSERT INTO cards(deck_id,position) VALUES (?,?)")
            .bind(deck_id)
            .bind((index + 1) as u32)
            .execute(&mut **tx)
            .await?
            .last_insert_id();
        let term_asset =
            sqlx::query("INSERT INTO assets(uploader_id,kind,body) VALUES (?,'TEXT',?)")
                .bind(user_id)
                .bind(term)
                .execute(&mut **tx)
                .await?
                .last_insert_id();
        let translation_asset =
            sqlx::query("INSERT INTO assets(uploader_id,kind,body) VALUES (?,'TEXT',?)")
                .bind(user_id)
                .bind(translation)
                .execute(&mut **tx)
                .await?
                .last_insert_id();
        sqlx::query(
            "INSERT INTO blocks(card_id,asset_id,position,mode,base_weight)
            VALUES (?, ?, 1, 'TEXT', 1), (?, ?, 2, 'TEXT', 1)",
        )
        .bind(card_id)
        .bind(term_asset)
        .bind(card_id)
        .bind(translation_asset)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn remove_unused_private_decks(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: u64,
) -> Result<(), ServiceError> {
    let deck_ids: Vec<u64> =
        sqlx::query_scalar("SELECT deck_id FROM decks WHERE owner_id=? AND is_public=0")
            .bind(user_id)
            .fetch_all(&mut **tx)
            .await?;
    for deck_id in deck_ids {
        let referenced: bool = sqlx::query_scalar(
            "SELECT EXISTS(
                SELECT 1 FROM module_decks md JOIN modules m USING(module_id)
                WHERE md.deck_id=? AND m.user_id<>?
            ) OR EXISTS(
                SELECT 1 FROM deck_subscriptions WHERE deck_id=? AND user_id<>?
            ) OR EXISTS(
                SELECT 1 FROM decks child WHERE child.parent_deck_id=?
            ) OR EXISTS(
                SELECT 1 FROM cards c JOIN blocks b USING(card_id)
                JOIN block_progress bp USING(block_id)
                WHERE c.deck_id=? AND bp.user_id<>?
            ) OR EXISTS(
                SELECT 1 FROM cards c JOIN blocks b USING(card_id)
                JOIN answers a USING(block_id)
                JOIN study_sessions ss USING(session_id)
                WHERE c.deck_id=? AND ss.user_id<>?
            ) OR EXISTS(
                SELECT 1 FROM cards c JOIN blocks b USING(card_id)
                JOIN lesson_tasks lt USING(block_id)
                JOIN lessons l USING(lesson_id)
                JOIN modules m USING(module_id)
                WHERE c.deck_id=? AND m.user_id<>?
            )",
        )
        .bind(deck_id)
        .bind(user_id)
        .bind(deck_id)
        .bind(user_id)
        .bind(deck_id)
        .bind(deck_id)
        .bind(user_id)
        .bind(deck_id)
        .bind(user_id)
        .bind(deck_id)
        .bind(user_id)
        .fetch_one(&mut **tx)
        .await?;
        if referenced {
            continue;
        }
        sqlx::query("DELETE FROM deck_tags WHERE deck_id=?")
            .bind(deck_id)
            .execute(&mut **tx)
            .await?;
        sqlx::query("DELETE FROM module_decks WHERE deck_id=?")
            .bind(deck_id)
            .execute(&mut **tx)
            .await?;
        sqlx::query("DELETE b FROM blocks b JOIN cards c USING(card_id) WHERE c.deck_id=?")
            .bind(deck_id)
            .execute(&mut **tx)
            .await?;
        sqlx::query("DELETE FROM cards WHERE deck_id=?")
            .bind(deck_id)
            .execute(&mut **tx)
            .await?;
        sqlx::query("DELETE FROM decks WHERE deck_id=?")
            .bind(deck_id)
            .execute(&mut **tx)
            .await?;
    }
    sqlx::query(
        "DELETE a FROM assets a
        LEFT JOIN blocks b USING(asset_id)
        LEFT JOIN users profile ON profile.avatar_asset_id=a.asset_id
        WHERE a.uploader_id=? AND b.block_id IS NULL AND profile.user_id IS NULL",
    )
    .bind(user_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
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
    let user_id: Option<u64> =
        sqlx::query_scalar("SELECT user_id FROM users WHERE username=? AND email=?")
            .bind(TEST_USERNAME)
            .bind(TEST_EMAIL)
            .fetch_optional(&state.db)
            .await?;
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
