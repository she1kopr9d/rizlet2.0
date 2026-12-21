use crate::{
    models::learning::NewModule,
    repositories::learning,
    services::math_model::{LearningModel, UserLearningSettings},
    services::{error::ServiceError, password},
    state::AppState,
};
use rand::RngCore;
use sqlx::MySqlPool;
use uuid::Uuid;

pub const TEST_USERNAME: &str = "test-user";
pub const TEST_EMAIL: &str = "test-user@rizlet.invalid";
pub const TEST_DECK_TITLES: [&str; 4] = [
    "Тестовый словарь 1",
    "Тестовый словарь 2",
    "Тестовый словарь 3",
    "Тестовый словарь 4",
];

const TEST_WORDS: [[(&str, &str); 5]; 4] = [
    [
        ("apple", "яблоко"),
        ("book", "книга"),
        ("water", "вода"),
        ("house", "дом"),
        ("friend", "друг"),
    ],
    [
        ("cat", "кошка"),
        ("dog", "собака"),
        ("bird", "птица"),
        ("fish", "рыба"),
        ("horse", "лошадь"),
    ],
    [
        ("red", "красный"),
        ("blue", "синий"),
        ("green", "зелёный"),
        ("black", "чёрный"),
        ("white", "белый"),
    ],
    [
        ("ticket", "билет"),
        ("train", "поезд"),
        ("hotel", "отель"),
        ("airport", "аэропорт"),
        ("map", "карта"),
    ],
];

pub struct TestUserCredentials {
    pub username: &'static str,
    pub email: &'static str,
    pub password: String,
    pub deck_titles: [&'static str; 4],
    pub cards_per_deck: usize,
}

pub async fn status(db: &MySqlPool) -> Result<(bool, usize, usize, usize), ServiceError> {
    let user_id: Option<u64> = sqlx::query_scalar("SELECT user_id FROM users WHERE username=?")
        .bind(TEST_USERNAME)
        .fetch_optional(db)
        .await?;
    let Some(user_id) = user_id else {
        return Ok((false, 0, 0, 0));
    };
    let deck_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM decks WHERE owner_id=? AND title IN (?,?,?,?)")
            .bind(user_id)
            .bind(TEST_DECK_TITLES[0])
            .bind(TEST_DECK_TITLES[1])
            .bind(TEST_DECK_TITLES[2])
            .bind(TEST_DECK_TITLES[3])
            .fetch_one(db)
            .await?;
    let (module_count, due_count): (i64, i64) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM modules WHERE user_id=?),
            (SELECT COUNT(*) FROM block_progress WHERE user_id=?
                AND state IN ('FREE','MATURE') AND due_date<=CURDATE())",
    )
    .bind(user_id)
    .bind(user_id)
    .fetch_one(db)
    .await?;
    Ok((
        true,
        deck_count as usize,
        module_count as usize,
        due_count as usize,
    ))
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

    let deck_ids = ensure_demo_decks(&mut tx, user_id).await?;
    let model = LearningModel::from_settings(UserLearningSettings {
        avg_time_sec: 20.0,
        time_factor: 9.0,
        iterations: 6,
        pass_threshold: 0.8,
    })
    .map_err(|error| ServiceError::Internal(error.to_string()))?;
    let module_ids = [
        create_fixture_module(&mut tx, user_id, deck_ids[1], "Демо: начатые уроки", model).await?,
        create_fixture_module(&mut tx, user_id, deck_ids[2], "Демо: экзамен готов", model).await?,
        create_fixture_module(&mut tx, user_id, deck_ids[3], "Демо: повторение", model).await?,
    ];
    complete_fixture_lessons(&mut tx, user_id, module_ids[1]).await?;
    complete_fixture_lessons(&mut tx, user_id, module_ids[2]).await?;
    seed_failed_exam(&mut tx, user_id, module_ids[2]).await?;
    sqlx::query("DELETE lc FROM lesson_completions lc JOIN lessons l USING(lesson_id) WHERE lc.user_id=? AND l.module_id=?")
        .bind(user_id)
        .bind(module_ids[2])
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE block_progress bp
        JOIN lesson_tasks lt ON lt.block_id=bp.block_id
        JOIN lessons l ON l.lesson_id=lt.lesson_id
        SET bp.state='LEARNING'
        WHERE bp.user_id=? AND l.module_id=?",
    )
    .bind(user_id)
    .bind(module_ids[2])
    .execute(&mut *tx)
    .await?;
    complete_fixture_lessons(&mut tx, user_id, module_ids[2]).await?;
    seed_passed_exam(&mut tx, user_id, module_ids[2]).await?;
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
    let existing: Option<(u64, String)> =
        sqlx::query_as("SELECT user_id,email FROM users WHERE username=? FOR UPDATE")
            .bind(TEST_USERNAME)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((user_id, email)) = existing else {
        return Ok(false);
    };
    if email != TEST_EMAIL {
        return Err(ServiceError::Conflict(
            "Логин test-user занят другой учётной записью; удаление отменено",
        ));
    }

    let shared_data: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM decks d WHERE (d.owner_id=? OR d.creator_id=?) AND (
                d.is_public=1 OR (d.creator_id=? AND d.owner_id<>?)
                OR EXISTS(SELECT 1 FROM decks child WHERE child.parent_deck_id=d.deck_id)
                OR EXISTS(SELECT 1 FROM module_decks md JOIN modules m USING(module_id) WHERE md.deck_id=d.deck_id AND m.user_id<>?)
                OR EXISTS(SELECT 1 FROM deck_subscriptions ds WHERE ds.deck_id=d.deck_id AND ds.user_id<>?)
                OR EXISTS(SELECT 1 FROM cards c JOIN blocks b USING(card_id) JOIN block_progress bp USING(block_id) WHERE c.deck_id=d.deck_id AND bp.user_id<>?)
                OR EXISTS(SELECT 1 FROM cards c JOIN blocks b USING(card_id) JOIN answers a USING(block_id) JOIN study_sessions ss USING(session_id) WHERE c.deck_id=d.deck_id AND ss.user_id<>?)
                OR EXISTS(SELECT 1 FROM cards c JOIN blocks b USING(card_id) JOIN lesson_tasks lt USING(block_id) JOIN lessons l USING(lesson_id) JOIN modules m USING(module_id) WHERE c.deck_id=d.deck_id AND m.user_id<>?)
            )
        ) OR EXISTS(
            SELECT 1 FROM assets a WHERE a.uploader_id=? AND (
                EXISTS(SELECT 1 FROM blocks b JOIN cards c USING(card_id) JOIN decks d USING(deck_id) WHERE b.asset_id=a.asset_id AND (d.owner_id<>? OR d.creator_id<>?))
                OR EXISTS(SELECT 1 FROM users u WHERE u.avatar_asset_id=a.asset_id AND u.user_id<>?)
            )
        )",
    )
    .bind(user_id).bind(user_id).bind(user_id).bind(user_id)
    .bind(user_id).bind(user_id).bind(user_id).bind(user_id).bind(user_id)
    .bind(user_id).bind(user_id).bind(user_id).bind(user_id)
    .fetch_one(&mut *tx)
    .await?;
    if shared_data {
        return Err(ServiceError::Conflict(
            "Тестовые материалы используются другими аккаунтами; удаление отменено",
        ));
    }

    invalidate_login_challenges(state, user_id).await?;
    sqlx::query("UPDATE users SET avatar_asset_id=NULL WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM user_roles WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "DELETE a FROM answers a JOIN study_sessions ss USING(session_id) WHERE ss.user_id=?",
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
    sqlx::query("DELETE FROM lesson_tasks WHERE lesson_id IN (SELECT lesson_id FROM lessons WHERE module_id IN (SELECT module_id FROM modules WHERE user_id=?))")
        .bind(user_id).execute(&mut *tx).await?;
    sqlx::query(
        "DELETE FROM exams WHERE module_id IN (SELECT module_id FROM modules WHERE user_id=?)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM module_decks WHERE module_id IN (SELECT module_id FROM modules WHERE user_id=?)")
        .bind(user_id).execute(&mut *tx).await?;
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
    sqlx::query("DELETE FROM learning_settings WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM user_stats WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM users WHERE user_id=?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    tracing::info!(user_id, "Administrator deleted test user and test data");
    Ok(true)
}

async fn ensure_demo_decks(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: u64,
) -> Result<[u64; 4], ServiceError> {
    let mut ids = [0; 4];
    for (index, title) in TEST_DECK_TITLES.iter().enumerate() {
        ids[index] = ensure_demo_deck(tx, user_id, title, &TEST_WORDS[index]).await?;
    }
    Ok(ids)
}

async fn ensure_demo_deck(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: u64,
    title: &str,
    words: &[(&str, &str); 5],
) -> Result<u64, ServiceError> {
    let deck_ids: Vec<u64> =
        sqlx::query_scalar("SELECT deck_id FROM decks WHERE owner_id=? AND title=? FOR UPDATE")
            .bind(user_id)
            .bind(title)
            .fetch_all(&mut **tx)
            .await?;
    if deck_ids.len() > 1 {
        return Err(ServiceError::Conflict(
            "Найдено несколько тестовых словарей с одним названием",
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
            "SELECT COUNT(DISTINCT card.card_id),COUNT(block.block_id),
                deck.creator_id,deck.source_code,deck.target_code,deck.is_public
            FROM decks deck LEFT JOIN cards card USING(deck_id)
            LEFT JOIN blocks block USING(card_id)
            WHERE deck.deck_id=? GROUP BY deck.deck_id",
        )
        .bind(deck_id)
        .fetch_one(&mut **tx)
        .await?;
        let existing_words: Vec<(String, String)> = sqlx::query_as(
            "SELECT source_asset.body,target_asset.body
            FROM cards c
            JOIN blocks source_block ON source_block.card_id=c.card_id AND source_block.position=1
            JOIN blocks target_block ON target_block.card_id=c.card_id AND target_block.position=2
            JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
            JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
            WHERE c.deck_id=? ORDER BY c.position",
        )
        .bind(deck_id)
        .fetch_all(&mut **tx)
        .await?;
        let expected_words = words
            .iter()
            .map(|(term, translation)| (term.to_string(), translation.to_string()))
            .collect::<Vec<_>>();
        if cards != 5
            || blocks != 10
            || creator_id != user_id
            || source_code != "en"
            || target_code != "ru"
            || is_public
            || existing_words != expected_words
        {
            return Err(ServiceError::Conflict(
                "Тестовый словарь изменён или используется не по шаблону; он не был перезаписан",
            ));
        }
        return Ok(*deck_id);
    }

    let deck_id = sqlx::query(
        "INSERT INTO decks(creator_id,owner_id,source_code,target_code,title,is_public)
        VALUES (?,?,'en','ru',?,0)",
    )
    .bind(user_id)
    .bind(user_id)
    .bind(title)
    .execute(&mut **tx)
    .await?
    .last_insert_id();
    for (index, (term, translation)) in words.iter().enumerate() {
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
    Ok(deck_id)
}

async fn create_fixture_module(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: u64,
    deck_id: u64,
    title: &str,
    model: LearningModel,
) -> Result<u64, ServiceError> {
    let meanings: Vec<u64> = sqlx::query_scalar(
        "SELECT target_block.block_id FROM cards c
        JOIN blocks target_block ON target_block.card_id=c.card_id AND target_block.position=2
        JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
        WHERE c.deck_id=? AND target_asset.kind='TEXT' ORDER BY c.position",
    )
    .bind(deck_id)
    .fetch_all(&mut **tx)
    .await?;
    let lesson_plan = model
        .lesson_plan(&meanings)
        .map_err(|error| ServiceError::Internal(error.to_string()))?;
    let lesson_sizes = lesson_plan.iter().map(Vec::len).collect::<Vec<_>>();
    let task_blocks = lesson_plan.into_iter().flatten().collect::<Vec<_>>();
    learning::create_module(
        tx,
        NewModule {
            user_id,
            title,
            deck_id,
            avg_time_sec: 20.0,
            time_factor: 9.0,
            iterations: 6,
            task_blocks: &task_blocks,
            meanings: &meanings,
            lesson_sizes: &lesson_sizes,
        },
    )
    .await
    .map_err(ServiceError::from)
}

async fn complete_fixture_lessons(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: u64,
    module_id: u64,
) -> Result<(), ServiceError> {
    sqlx::query(
        "INSERT INTO lesson_completions(user_id,lesson_id)
        SELECT ?,lesson_id FROM lessons WHERE module_id=?",
    )
    .bind(user_id)
    .bind(module_id)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "UPDATE block_progress bp
        JOIN lesson_tasks lt ON lt.block_id=bp.block_id
        JOIN lessons l ON l.lesson_id=lt.lesson_id
        SET bp.state='READY'
        WHERE bp.user_id=? AND l.module_id=? AND bp.state IN ('NEW','LEARNING','READY')",
    )
    .bind(user_id)
    .bind(module_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn seed_passed_exam(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: u64,
    module_id: u64,
) -> Result<(), ServiceError> {
    let session_id = sqlx::query(
        "INSERT INTO study_sessions(user_id,exam_module_id,started_at,finished_at,passed,legacy_exercises)
        VALUES (?,?,UTC_TIMESTAMP(3),UTC_TIMESTAMP(3),1,0)",
    )
    .bind(user_id)
    .bind(module_id)
    .execute(&mut **tx)
    .await?
    .last_insert_id();
    let meanings: Vec<(u64, String)> = sqlx::query_as(
        "SELECT target_block.block_id,target_asset.body
        FROM module_decks md JOIN cards c USING(deck_id)
        JOIN blocks target_block ON target_block.card_id=c.card_id AND target_block.position=2
        JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
        WHERE md.module_id=? AND target_asset.kind='TEXT' ORDER BY c.position",
    )
    .bind(module_id)
    .fetch_all(&mut **tx)
    .await?;
    for (index, (block_id, translation)) in meanings.iter().enumerate() {
        sqlx::query(
            "INSERT INTO answers(session_id,sequence_no,block_id,response_text,elapsed_sec,is_correct,quality,weight_used)
            VALUES (?,?,?,?,45,1,4,1)",
        )
        .bind(session_id)
        .bind((index + 1) as u32)
        .bind(block_id)
        .bind(translation)
        .execute(&mut **tx)
        .await?;
    }
    sqlx::query(
        "UPDATE block_progress bp
        JOIN lesson_tasks lt ON lt.block_id=bp.block_id
        JOIN lessons l ON l.lesson_id=lt.lesson_id
        SET bp.state='FREE',bp.ease_factor=2.5,bp.cycle_count=3,
            bp.interval_days=21,bp.due_date=CURDATE()
        WHERE bp.user_id=? AND l.module_id=? AND bp.state='READY'",
    )
    .bind(user_id)
    .bind(module_id)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "UPDATE user_stats SET exam_streak=1,
            max_exam_streak=GREATEST(max_exam_streak,1),last_activity_date=CURDATE()
        WHERE user_id=?",
    )
    .bind(user_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn seed_failed_exam(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: u64,
    module_id: u64,
) -> Result<(), ServiceError> {
    let session_id = sqlx::query(
        "INSERT INTO study_sessions(user_id,exam_module_id,started_at,finished_at,passed,legacy_exercises)
        VALUES (?,?,UTC_TIMESTAMP(3),UTC_TIMESTAMP(3),0,0)",
    )
    .bind(user_id)
    .bind(module_id)
    .execute(&mut **tx)
    .await?
    .last_insert_id();
    let block_ids: Vec<u64> = sqlx::query_scalar(
        "SELECT target_block.block_id
        FROM module_decks md JOIN cards c USING(deck_id)
        JOIN blocks target_block ON target_block.card_id=c.card_id AND target_block.position=2
        JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
        WHERE md.module_id=? AND target_asset.kind='TEXT' ORDER BY c.position",
    )
    .bind(module_id)
    .fetch_all(&mut **tx)
    .await?;
    for (index, block_id) in block_ids.iter().enumerate() {
        sqlx::query(
            "INSERT INTO answers(session_id,sequence_no,block_id,response_text,elapsed_sec,is_correct,quality,weight_used)
            VALUES (?,?,?,'incorrect demo answer',54,0,0,1)",
        )
        .bind(session_id)
        .bind((index + 1) as u32)
        .bind(block_id)
        .execute(&mut **tx)
        .await?;
    }
    sqlx::query("UPDATE user_stats SET last_activity_date=CURDATE() WHERE user_id=?")
        .bind(user_id)
        .execute(&mut **tx)
        .await?;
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
