use crate::models::learning::{
    ExerciseType, LearnerChoice, LearnerLesson, LearnerLessonSummary, LearnerModule,
    LearningHistory, LearningHistoryAnswer, LearningHistorySession, LessonAnswer,
    LessonAnswerHistory, LessonPreview, LessonPreviewWord, LessonResult, ModuleProgress, NewModule,
    VerificationStrategy,
};
use crate::utils::exercises::{ExerciseFactory, choices_for};
use crate::utils::study_state::StudyState;
use rust_decimal::{Decimal, prelude::ToPrimitive};
use sqlx::{MySql, Transaction};

#[derive(Debug, Clone)]
pub struct AnswerContext {
    pub block_id: u64,
    pub correct_choice_id: u64,
    pub choices: Vec<LearnerChoice>,
    pub verification: VerificationStrategy,
    pub exercise_type: ExerciseType,
    pub legacy_exercises: bool,
    pub term: String,
    pub translation: String,
    pub avg_time_sec: f64,
    pub time_factor: f64,
    pub iterations: u8,
}

pub async fn answer_context(
    db: &sqlx::MySqlPool,
    user_id: u64,
    lesson_id: u64,
    position: u32,
) -> sqlx::Result<AnswerContext> {
    let (
        block_id,
        source_block_id,
        deck_id,
        term,
        translation,
        source_code,
        target_code,
        avg_time_sec,
        time_factor,
        iterations,
        legacy_exercises,
    ): (
        u64,
        u64,
        u64,
        String,
        String,
        String,
        String,
        Decimal,
        Decimal,
        u8,
        bool,
    ) = sqlx::query_as(
        "SELECT target_block.block_id, source_block.block_id, md.deck_id, source_asset.body, target_asset.body,
            d.source_code, d.target_code, m.avg_time_sec, m.time_factor, m.iterations,
            EXISTS(
                SELECT 1 FROM study_sessions s
                WHERE s.lesson_id=l.lesson_id AND s.user_id=m.user_id AND s.legacy_exercises
            )
        FROM lesson_tasks lt
        JOIN lessons l USING(lesson_id)
        JOIN modules m USING(module_id)
        JOIN module_decks md USING(module_id)
        JOIN decks d USING(deck_id)
        JOIN blocks target_block ON target_block.block_id=lt.block_id
            AND target_block.position=2
        JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
        JOIN blocks source_block ON source_block.card_id=target_block.card_id
            AND source_block.position=1
        JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
        WHERE lt.lesson_id=?
            AND lt.position=?
            AND m.user_id=?
            AND source_asset.kind='TEXT'
            AND target_asset.kind='TEXT'
            AND NOT EXISTS(
                SELECT 1 FROM lesson_tasks earlier
                WHERE earlier.lesson_id=l.lesson_id
                    AND earlier.position<lt.position
                    AND NOT EXISTS(
                        SELECT 1 FROM answers answered
                        JOIN study_sessions active_session USING(session_id)
                        WHERE active_session.user_id=m.user_id
                            AND active_session.lesson_id=l.lesson_id
                            AND active_session.finished_at IS NULL
                            AND answered.sequence_no=earlier.position
                    )
            )
            AND (EXISTS(SELECT 1
                FROM lesson_completions c
                WHERE c.user_id=m.user_id
                    AND c.lesson_id=l.lesson_id)
                OR NOT EXISTS(SELECT 1
                FROM lessons previous
                WHERE previous.module_id=m.module_id
                    AND previous.position<l.position
                    AND NOT EXISTS(SELECT 1
                    FROM lesson_completions done
                    WHERE done.user_id=m.user_id
                        AND done.lesson_id=previous.lesson_id)))",
    )
    .bind(lesson_id)
    .bind(position)
    .bind(user_id)
    .fetch_one(db)
    .await?;
    let avg_time_sec = avg_time_sec
        .to_f64()
        .ok_or_else(|| sqlx::Error::Decode(std::io::Error::other("Invalid avg_time_sec").into()))?;
    let time_factor = time_factor
        .to_f64()
        .ok_or_else(|| sqlx::Error::Decode(std::io::Error::other("Invalid time_factor").into()))?;
    let definition =
        ExerciseFactory::create(position, &source_code, &target_code, legacy_exercises);
    let exercise_type = definition.exercise_type;
    let (choice_pool, correct_choice_id) = match exercise_type {
        ExerciseType::ChooseTerm => {
            let pool: Vec<(u64, String)> = sqlx::query_as(
                "SELECT source_block.block_id, source_asset.body
                FROM cards c
                JOIN blocks source_block ON source_block.card_id=c.card_id AND source_block.position=1
                JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
                WHERE c.deck_id=? AND source_asset.kind='TEXT' ORDER BY c.position",
            )
            .bind(deck_id)
            .fetch_all(db)
            .await?;
            (Some(pool), source_block_id)
        }
        ExerciseType::ChooseTranslation => {
            let pool: Vec<(u64, String)> = sqlx::query_as(
                "SELECT target_block.block_id, target_asset.body
                FROM cards c
                JOIN blocks target_block ON target_block.card_id=c.card_id AND target_block.position=2
                JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
                WHERE c.deck_id=? AND target_asset.kind='TEXT' ORDER BY c.position",
            )
            .bind(deck_id)
            .fetch_all(db)
            .await?;
            (Some(pool), block_id)
        }
        _ => (None, 0),
    };
    let choices = choice_pool
        .map(|pool| choices_for(&pool, correct_choice_id))
        .unwrap_or_default();
    let definition = definition.with_available_choices(choices.len());
    Ok(AnswerContext {
        block_id,
        correct_choice_id,
        choices,
        verification: definition.verification,
        exercise_type: definition.exercise_type,
        legacy_exercises,
        term,
        translation,
        avg_time_sec,
        time_factor,
        iterations,
    })
}

pub async fn record_lesson_answer(
    db: &sqlx::MySqlPool,
    answer: LessonAnswer<'_>,
) -> sqlx::Result<Option<String>> {
    let LessonAnswer {
        user_id,
        lesson_id,
        position,
        block_id,
        response_text,
        elapsed_sec,
        is_correct,
        quality,
        weight_used,
        legacy_exercises,
    } = answer;
    let mut tx = db.begin().await?;
    sqlx::query("SELECT lesson_id FROM lessons WHERE lesson_id=? FOR UPDATE")
        .bind(lesson_id)
        .fetch_one(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT IGNORE INTO block_progress(user_id,block_id,current_weight)
        SELECT ?,block_id,base_weight FROM blocks WHERE block_id=?",
    )
    .bind(user_id)
    .bind(block_id)
    .execute(&mut *tx)
    .await?;
    let session: Option<(u64, bool)> = sqlx::query_as(
        "SELECT session_id, legacy_exercises
        FROM study_sessions
        WHERE user_id=?
            AND lesson_id=?
            AND finished_at IS NULL
        ORDER BY session_id DESC
        LIMIT 1
        FOR UPDATE",
    )
    .bind(user_id)
    .bind(lesson_id)
    .fetch_optional(&mut *tx)
    .await?;
    let session_id = if let Some((id, session_legacy_exercises)) = session {
        if session_legacy_exercises != legacy_exercises {
            tx.rollback().await?;
            return Ok(None);
        }
        id
    } else {
        sqlx::query(
            "INSERT INTO study_sessions(user_id, lesson_id, legacy_exercises) VALUES (?, ?, ?)",
        )
        .bind(user_id)
        .bind(lesson_id)
        .bind(legacy_exercises)
        .execute(&mut *tx)
        .await?
        .last_insert_id()
    };
    let existing: Option<(u64, Option<String>)> = sqlx::query_as(
        "SELECT block_id,response_text FROM answers WHERE session_id=? AND sequence_no=? FOR UPDATE",
    )
        .bind(session_id)
        .bind(position)
        .fetch_optional(&mut *tx)
        .await?;
    if let Some((saved_block, saved_response)) = existing {
        tx.rollback().await?;
        return if saved_block == block_id && saved_response.as_deref() == Some(response_text) {
            let state: String = sqlx::query_scalar(
                "SELECT CAST(state AS CHAR CHARACTER SET utf8mb4)
                FROM block_progress WHERE user_id=? AND block_id=?",
            )
            .bind(user_id)
            .bind(block_id)
            .fetch_one(db)
            .await?;
            Ok(Some(state))
        } else {
            Ok(None)
        };
    }
    sqlx::query(
        "INSERT INTO answers(session_id, sequence_no, block_id, response_text, elapsed_sec, is_correct, quality, weight_used)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
            .bind(session_id)
            .bind(position)
            .bind(block_id)
            .bind(response_text)
            .bind(elapsed_sec)
            .bind(is_correct)
            .bind(quality)
            .bind(weight_used)
            .execute(&mut *tx)
            .await?;
    let (stored, last_meeting): (String, bool) = sqlx::query_as(
        "SELECT CAST(bp.state AS CHAR CHARACTER SET utf8mb4),
            NOT EXISTS (
                SELECT 1 FROM lesson_tasks future_task
                JOIN lessons future_lesson USING(lesson_id)
                WHERE future_lesson.module_id=current_lesson.module_id
                    AND future_lesson.position>current_lesson.position
                    AND future_task.block_id=bp.block_id
            )
        FROM block_progress bp
        JOIN lessons current_lesson ON current_lesson.lesson_id=?
        WHERE bp.user_id=? AND bp.block_id=? FOR UPDATE",
    )
    .bind(lesson_id)
    .bind(user_id)
    .bind(block_id)
    .fetch_one(&mut *tx)
    .await?;
    let current = StudyState::from_storage(&stored)
        .ok_or_else(|| sqlx::Error::Protocol(format!("Unknown progress state: {stored}")))?;
    let next = current.after_lesson(last_meeting);
    if next != current {
        sqlx::query("UPDATE block_progress SET state=? WHERE user_id=? AND block_id=?")
            .bind(next.as_str())
            .bind(user_id)
            .bind(block_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Some(next.as_str().to_owned()))
}

pub async fn learner_module(
    db: &sqlx::MySqlPool,
    user_id: u64,
    module_id: u64,
    page: crate::common::pagination::Pagination,
) -> sqlx::Result<LearnerModule> {
    let mut tx = db.begin().await?;
    let title: String =
        sqlx::query_scalar("SELECT title FROM modules WHERE module_id=? AND user_id=?")
            .bind(module_id)
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;
    let (total, completed_lessons): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*),COUNT(c.lesson_id) FROM lessons l
         LEFT JOIN lesson_completions c ON c.lesson_id=l.lesson_id AND c.user_id=?
         WHERE l.module_id=?",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_one(&mut *tx)
    .await?;
    let next_lesson = sqlx::query_as::<_, LearnerLessonSummary>(
        "SELECT l.lesson_id,l.position,
            (SELECT COUNT(*) FROM lesson_tasks t WHERE t.lesson_id=l.lesson_id) AS task_count,
            FALSE AS completed, TRUE AS is_available
         FROM lessons l WHERE l.module_id=? AND NOT EXISTS(
            SELECT 1 FROM lesson_completions c WHERE c.user_id=? AND c.lesson_id=l.lesson_id)
         ORDER BY l.position,l.lesson_id LIMIT 1",
    )
    .bind(module_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;
    let lessons = sqlx::query_as::<_, LearnerLessonSummary>(
        "SELECT l.lesson_id, l.position, COUNT(t.position) AS task_count, EXISTS(SELECT 1
            FROM lesson_completions c
            WHERE c.user_id=m.user_id
                AND c.lesson_id=l.lesson_id) AS completed, (EXISTS(SELECT 1
                FROM lesson_completions c
                WHERE c.user_id=m.user_id
                    AND c.lesson_id=l.lesson_id)
                OR NOT EXISTS(SELECT 1
                FROM lessons previous
                WHERE previous.module_id=m.module_id
                    AND previous.position<l.position
                    AND NOT EXISTS(SELECT 1
                    FROM lesson_completions done
                    WHERE done.user_id=m.user_id
                        AND done.lesson_id=previous.lesson_id))) AS is_available
        FROM lessons l
        JOIN modules m USING(module_id)
        LEFT JOIN lesson_tasks t USING(lesson_id)
        WHERE l.module_id=?
        GROUP BY l.lesson_id, l.position, m.user_id, m.module_id
        ORDER BY l.position,l.lesson_id LIMIT ? OFFSET ?",
    )
    .bind(module_id)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(LearnerModule {
        lessons_meta: page.meta(total as u64),
        completed_lessons,
        next_lesson,
        module_id,
        title,
        lessons,
    })
}

pub async fn learner_modules(
    db: &sqlx::MySqlPool,
    user_id: u64,
    page: crate::common::pagination::Pagination,
) -> sqlx::Result<crate::common::pagination::Page<ModuleProgress>> {
    let mut tx = db.begin().await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM modules WHERE user_id=?")
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await?;

    let modules = sqlx::query_as::<_, ModuleProgress>(
        "SELECT m.module_id,m.title,COUNT(l.lesson_id) lesson_count,
            COUNT(c.lesson_id) completed_lessons,
            MIN(CASE WHEN c.lesson_id IS NULL THEN l.position END) next_position
         FROM (SELECT module_id,title,position,user_id FROM modules
            WHERE user_id=? ORDER BY position,module_id LIMIT ? OFFSET ?) m
         LEFT JOIN lessons l USING(module_id)
         LEFT JOIN lesson_completions c ON c.lesson_id=l.lesson_id AND c.user_id=m.user_id
         GROUP BY m.module_id,m.title,m.position
         ORDER BY m.position,m.module_id",
    )
    .bind(user_id)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(page.finish(modules, total as u64))
}

pub async fn learner_lesson(
    db: &sqlx::MySqlPool,
    user_id: u64,
    lesson_id: u64,
) -> sqlx::Result<LearnerLesson> {
    let (
        module_id,
        module_title,
        source_code,
        target_code,
        position,
        lesson_count,
        completed,
        legacy_exercises,
    ): (u64, String, String, String, u32, i64, bool, bool) = sqlx::query_as(
        "SELECT m.module_id, m.title, d.source_code, d.target_code, l.position, (SELECT COUNT(*)
            FROM lessons all_l
            WHERE all_l.module_id=m.module_id), EXISTS(SELECT 1
            FROM lesson_completions c
            WHERE c.user_id=m.user_id
                AND c.lesson_id=l.lesson_id),
            EXISTS(
                SELECT 1 FROM study_sessions s
                WHERE s.lesson_id=l.lesson_id AND s.user_id=m.user_id AND s.legacy_exercises
            )
        FROM lessons l
        JOIN modules m USING(module_id)
        JOIN module_decks md USING(module_id)
        JOIN decks d USING(deck_id)
        WHERE l.lesson_id=?
            AND m.user_id=?
            AND (EXISTS(SELECT 1
                FROM lesson_completions c
                WHERE c.user_id=m.user_id
                    AND c.lesson_id=l.lesson_id)
                OR NOT EXISTS(SELECT 1
                FROM lessons previous
                WHERE previous.module_id=m.module_id
                    AND previous.position<l.position
                    AND NOT EXISTS(SELECT 1
                    FROM lesson_completions done
                    WHERE done.user_id=m.user_id
                        AND done.lesson_id=previous.lesson_id)))",
    )
    .bind(lesson_id)
    .bind(user_id)
    .fetch_one(db)
    .await?;
    let rows: Vec<(u32, u64, u64, String, String, String, String)> = sqlx::query_as(
        "SELECT lt.position, lt.block_id, source_block.block_id, source_asset.body, target_asset.body, d.source_code, d.target_code
        FROM lesson_tasks lt
        JOIN blocks answer_block ON answer_block.block_id=lt.block_id
            AND answer_block.position=2
        JOIN blocks source_block ON source_block.card_id=answer_block.card_id
            AND source_block.position=1
        JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
        JOIN assets target_asset ON target_asset.asset_id=answer_block.asset_id
        JOIN lessons l USING(lesson_id)
        JOIN module_decks md USING(module_id)
        JOIN decks d USING(deck_id)
        WHERE lt.lesson_id=?
            AND source_asset.kind='TEXT'
            AND target_asset.kind='TEXT'
        ORDER BY lt.position",
    )
    .bind(lesson_id)
    .fetch_all(db)
    .await?;
    let (source_pool, target_pool): (Vec<(u64, String)>, Vec<(u64, String)>) = {
        let deck_id: u64 = sqlx::query_scalar(
            "SELECT md.deck_id FROM lessons l JOIN module_decks md USING(module_id) WHERE l.lesson_id=?",
        )
            .bind(lesson_id)
            .fetch_one(db)
            .await?;
        let pool: Vec<(u64, u64, String, String)> = sqlx::query_as(
            "SELECT source_block.block_id, target_block.block_id, source_asset.body, target_asset.body
            FROM cards c
            JOIN decks d USING(deck_id)
            JOIN blocks source_block ON source_block.card_id=c.card_id
                AND source_block.position=1
            JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
            JOIN blocks target_block ON target_block.card_id=c.card_id
                AND target_block.position=2
            JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
            WHERE c.deck_id=?
                AND source_asset.kind='TEXT'
                AND target_asset.kind='TEXT'
            ORDER BY c.position",
        )
        .bind(deck_id)
        .fetch_all(db)
        .await?;
        (
            pool.iter().map(|row| (row.0, row.2.clone())).collect(),
            pool.iter().map(|row| (row.1, row.3.clone())).collect(),
        )
    };
    let mut tasks = Vec::with_capacity(rows.len());
    for (position, block_id, source_block_id, term, translation, term_code, translation_code) in
        rows
    {
        let definition =
            ExerciseFactory::create(position, &term_code, &translation_code, legacy_exercises);
        let exercise_type = definition.exercise_type;
        let options = match exercise_type {
            ExerciseType::ChooseTranslation => choices_for(&target_pool, block_id),
            ExerciseType::ChooseTerm => choices_for(&source_pool, source_block_id),
            _ => Vec::new(),
        };
        let definition = definition.with_available_choices(options.len());
        tasks.push(definition.task(position, block_id, term, translation, options));
    }
    let answered_positions = sqlx::query_scalar::<_, u32>(
        "SELECT sequence_no FROM answers WHERE session_id=(
        SELECT session_id FROM study_sessions WHERE user_id=? AND lesson_id=? AND finished_at IS NULL
        ORDER BY session_id DESC LIMIT 1) ORDER BY sequence_no",
    )
        .bind(user_id)
        .bind(lesson_id)
        .fetch_all(db)
        .await?;
    Ok(LearnerLesson {
        answered_positions,
        module_id,
        module_title,
        source_code,
        target_code,
        lesson_id,
        position,
        lesson_count: lesson_count as usize,
        completed,
        tasks,
    })
}

pub async fn lesson_preview(
    db: &sqlx::MySqlPool,
    user_id: u64,
    lesson_id: u64,
    page: crate::common::pagination::Pagination,
) -> sqlx::Result<LessonPreview> {
    let (module_id, module_title, position, lesson_count, source_code, target_code): (
        u64,
        String,
        u32,
        i64,
        String,
        String,
    ) = sqlx::query_as(
        "SELECT m.module_id, m.title, l.position, (SELECT COUNT(*)
            FROM lessons all_l
            WHERE all_l.module_id=m.module_id), d.source_code, d.target_code
        FROM lessons l
        JOIN modules m USING(module_id)
        JOIN module_decks md USING(module_id)
        JOIN decks d USING(deck_id)
        WHERE l.lesson_id=?
            AND m.user_id=?
            AND (EXISTS(SELECT 1
                FROM lesson_completions c
                WHERE c.user_id=m.user_id
                    AND c.lesson_id=l.lesson_id)
                OR NOT EXISTS(SELECT 1
                FROM lessons previous
                WHERE previous.module_id=m.module_id
                    AND previous.position<l.position
                    AND NOT EXISTS(SELECT 1
                    FROM lesson_completions done
                    WHERE done.user_id=m.user_id
                        AND done.lesson_id=previous.lesson_id)))",
    )
    .bind(lesson_id)
    .bind(user_id)
    .fetch_one(db)
    .await?;
    let filter = "FROM lesson_tasks lt
        JOIN blocks target_block ON target_block.block_id=lt.block_id
            AND target_block.position=2
        JOIN blocks source_block ON source_block.card_id=target_block.card_id
            AND source_block.position=1
        JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
        JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
        WHERE lt.lesson_id=?
            AND source_asset.kind='TEXT'
            AND target_asset.kind='TEXT'";
    let mut tx = db.begin().await?;
    let total: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) {filter}"))
        .bind(lesson_id)
        .fetch_one(&mut *tx)
        .await?;
    let words: Vec<LessonPreviewWord> = sqlx::query_as(&format!(
        "SELECT source_asset.body AS term,target_asset.body AS translation
        {filter} ORDER BY lt.position LIMIT ? OFFSET ?"
    ))
    .bind(lesson_id)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(LessonPreview {
        words_meta: page.meta(total as u64),
        module_id,
        module_title,
        lesson_id,
        position,
        lesson_count: lesson_count as usize,
        source_code,
        target_code,
        words,
    })
}

pub async fn module_history(
    db: &sqlx::MySqlPool,
    user_id: u64,
    module_id: u64,
    sessions_page: crate::common::pagination::Pagination,
    exam_attempts_page: crate::common::pagination::Pagination,
) -> sqlx::Result<LearningHistory> {
    let _: u64 =
        sqlx::query_scalar("SELECT module_id FROM modules WHERE module_id=? AND user_id=?")
            .bind(module_id)
            .bind(user_id)
            .fetch_one(db)
            .await?;
    let session_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM study_sessions s JOIN lessons l USING(lesson_id)
         WHERE s.user_id=? AND l.module_id=?",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_one(db)
    .await?;
    let exam_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM study_sessions WHERE user_id=? AND exam_module_id=? AND finished_at IS NOT NULL",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_one(db)
    .await?;
    let sessions: Vec<(
        u64,
        u64,
        u32,
        chrono::NaiveDateTime,
        Option<chrono::NaiveDateTime>,
        bool,
    )> = sqlx::query_as(
        "SELECT s.session_id, l.lesson_id, l.position, s.started_at, s.finished_at, s.legacy_exercises
        FROM study_sessions s
        JOIN lessons l USING(lesson_id)
        WHERE s.user_id=?
            AND l.module_id=?
        ORDER BY s.started_at DESC, s.session_id DESC LIMIT ? OFFSET ?",
    )
    .bind(user_id)
    .bind(module_id)
    .bind(sessions_page.limit())
    .bind(sessions_page.offset())
    .fetch_all(db)
    .await?;
    let mut result = Vec::with_capacity(sessions.len());
    for (session_id, lesson_id, lesson_position, started_at, finished_at, legacy_exercises) in
        sessions
    {
        let rows = sqlx::query_as::<_, LessonAnswerHistory>(
            "SELECT a.sequence_no, a.response_text, source_asset.body AS term,
                target_asset.body AS translation, d.source_code, d.target_code,
                a.is_correct, a.elapsed_sec, a.quality, a.weight_used
            FROM answers a
            JOIN blocks target_block ON target_block.block_id=a.block_id
                AND target_block.position=2
            JOIN blocks source_block ON source_block.card_id=target_block.card_id
                AND source_block.position=1
            JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
            JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
            JOIN lessons l ON l.lesson_id=?
            JOIN module_decks md USING(module_id)
            JOIN decks d USING(deck_id)
            WHERE a.session_id=?
            ORDER BY a.sequence_no",
        )
        .bind(lesson_id)
        .bind(session_id)
        .fetch_all(db)
        .await?;
        let answers = rows
            .into_iter()
            .map(
                |LessonAnswerHistory {
                     sequence_no,
                     response_text,
                     term,
                     translation,
                     source_code,
                     target_code,
                     is_correct,
                     elapsed_sec,
                     quality,
                     weight_used,
                 }| {
                    let mode = ExerciseFactory::create(
                        sequence_no,
                        &source_code,
                        &target_code,
                        legacy_exercises,
                    );
                    let expected = mode
                        .exercise_type
                        .correct_answer(&term, &translation)
                        .to_owned();
                    LearningHistoryAnswer {
                        sequence_no,
                        response_text,
                        correct_answer: expected,
                        is_correct,
                        elapsed_sec: elapsed_sec.to_f64().unwrap_or_default(),
                        quality: quality.to_f64().unwrap_or_default(),
                        weight_used: weight_used.to_f64().unwrap_or_default(),
                        term,
                    }
                },
            )
            .collect();
        result.push(LearningHistorySession {
            session_id,
            lesson_position,
            started_at: started_at.and_utc(),
            finished_at: finished_at.map(|value| value.and_utc()),
            answers,
        });
    }
    Ok(LearningHistory {
        sessions_meta: sessions_page.meta(session_count as u64),
        exam_attempts_meta: exam_attempts_page.meta(exam_count as u64),
        module_id,
        sessions: result,
        exam_attempts: crate::repositories::exams::history(
            db,
            user_id,
            module_id,
            exam_attempts_page,
        )
        .await?,
    })
}

pub async fn complete_lesson(
    db: &sqlx::MySqlPool,
    user_id: u64,
    lesson_id: u64,
) -> sqlx::Result<Option<LessonResult>> {
    let mut tx = db.begin().await?;
    let module_id: u64 = sqlx::query_scalar(
        "SELECT m.module_id
        FROM lessons l
        JOIN modules m USING(module_id)
        WHERE l.lesson_id=?
            AND m.user_id=?
        FOR UPDATE",
    )
    .bind(lesson_id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await?;
    let blocked: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1
        FROM lessons previous
        WHERE previous.module_id=?
            AND previous.position<(SELECT current_l.position
            FROM lessons current_l
            WHERE current_l.lesson_id=?)
            AND NOT EXISTS(SELECT 1
            FROM lesson_completions c
            WHERE c.user_id=?
                AND c.lesson_id=previous.lesson_id))",
    )
    .bind(module_id)
    .bind(lesson_id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await?;
    if blocked {
        return Ok(None);
    }
    let session: Option<(u64, bool)> = sqlx::query_as(
        "SELECT session_id, finished_at IS NOT NULL FROM study_sessions
        WHERE user_id=? AND lesson_id=? ORDER BY finished_at IS NULL DESC, session_id DESC LIMIT 1 FOR UPDATE",
    )
        .bind(user_id)
        .bind(lesson_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((session_id, finished)) = session else {
        return Ok(None);
    };
    let (correct, incorrect): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(CASE WHEN is_correct THEN 1 END), COUNT(CASE WHEN NOT is_correct THEN 1 END)
        FROM answers WHERE session_id=?",
    )
    .bind(session_id)
    .fetch_one(&mut *tx)
    .await?;
    if !finished {
        let expected: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM lesson_tasks WHERE lesson_id=?")
                .bind(lesson_id)
                .fetch_one(&mut *tx)
                .await?;
        if expected == 0 || correct + incorrect != expected {
            return Ok(None);
        }
        sqlx::query("UPDATE study_sessions SET finished_at=UTC_TIMESTAMP(3) WHERE session_id=?")
            .bind(session_id)
            .execute(&mut *tx)
            .await?;
        // Обе записи должны относиться к одному дню, даже если транзакция пересекла полночь.
        sqlx::query(
            "INSERT IGNORE INTO lesson_completions(user_id,lesson_id,completed_at)
             SELECT user_id,lesson_id,finished_at FROM study_sessions WHERE session_id=?",
        )
        .bind(session_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(Some(LessonResult { correct, incorrect }))
}

pub async fn meanings_for_owned_deck(
    tx: &mut Transaction<'_, MySql>,
    user_id: u64,
    deck_id: u64,
) -> Result<(String, Vec<u64>, bool), sqlx::Error> {
    let title: String = sqlx::query_scalar(
        "SELECT d.title
        FROM decks d
        WHERE d.deck_id=?
            AND (d.owner_id=?
                OR (d.is_public=1
                    AND EXISTS(SELECT 1
                    FROM deck_subscriptions s
                    WHERE s.deck_id=d.deck_id
                        AND s.user_id=?)))
        FOR UPDATE",
    )
    .bind(deck_id)
    .bind(user_id)
    .bind(user_id)
    .fetch_one(&mut **tx)
    .await?;
    let used: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1
        FROM module_decks md
        JOIN modules m USING(module_id)
        WHERE md.deck_id=?
            AND m.user_id=?)",
    )
    .bind(deck_id)
    .bind(user_id)
    .fetch_one(&mut **tx)
    .await?;
    let ids = sqlx::query_scalar::<_, u64>(
        "SELECT b.block_id
        FROM cards c
        JOIN blocks b ON b.card_id=c.card_id
            AND b.position=2
        WHERE c.deck_id=?
        ORDER BY c.position, b.position
        LIMIT 301",
    )
    .bind(deck_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok((title, ids, used))
}

pub async fn settings(
    tx: &mut Transaction<'_, MySql>,
    user_id: u64,
) -> Result<(f64, f64, usize, f64), sqlx::Error> {
    let (avg, factor, iterations, threshold): (Decimal, Decimal, u32, Decimal) = sqlx::query_as(
        "SELECT avg_time_sec, time_factor, iterations, pass_threshold
        FROM learning_settings
        WHERE user_id=?
        FOR UPDATE",
    )
    .bind(user_id)
    .fetch_one(&mut **tx)
    .await?;
    let avg = avg
        .to_f64()
        .ok_or_else(|| sqlx::Error::Decode(std::io::Error::other("Invalid avg_time_sec").into()))?;
    let factor = factor
        .to_f64()
        .ok_or_else(|| sqlx::Error::Decode(std::io::Error::other("Invalid time_factor").into()))?;
    let threshold = threshold.to_f64().ok_or_else(|| {
        sqlx::Error::Decode(std::io::Error::other("Invalid pass_threshold").into())
    })?;
    Ok((avg, factor, iterations as usize, threshold))
}

pub async fn create_module(
    tx: &mut Transaction<'_, MySql>,
    module: NewModule<'_>,
) -> sqlx::Result<u64> {
    let NewModule {
        user_id,
        title,
        deck_id,
        avg_time_sec,
        time_factor,
        iterations,
        task_blocks,
        meanings,
        lesson_sizes,
    } = module;
    sqlx::query("SELECT user_id FROM users WHERE user_id=? FOR UPDATE")
        .bind(user_id)
        .fetch_one(&mut **tx)
        .await?;
    let position: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(position),0)+1 FROM modules WHERE user_id=?")
            .bind(user_id)
            .fetch_one(&mut **tx)
            .await?;
    let result = sqlx::query(
        "INSERT INTO modules(user_id, position, title, avg_time_sec, time_factor, iterations)
        VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(user_id)
    .bind(position)
    .bind(title)
    .bind(avg_time_sec)
    .bind(time_factor)
    .bind(iterations as u32)
    .execute(&mut **tx)
    .await?;
    let module_id = result.last_insert_id();
    sqlx::query("INSERT INTO module_decks(module_id,deck_id) VALUES (?,?)")
        .bind(module_id)
        .bind(deck_id)
        .execute(&mut **tx)
        .await?;

    let mut tasks = task_blocks.iter();
    for (lesson_index, size) in lesson_sizes.iter().enumerate() {
        let result = sqlx::query("INSERT INTO lessons(module_id,position) VALUES (?,?)")
            .bind(module_id)
            .bind((lesson_index + 1) as u32)
            .execute(&mut **tx)
            .await?;
        let lesson_id = result.last_insert_id();
        for task_position in 1..=*size {
            let block_id = tasks
                .next()
                .expect("lesson size must match curriculum length");
            sqlx::query("INSERT INTO lesson_tasks(lesson_id,position,block_id) VALUES (?,?,?)")
                .bind(lesson_id)
                .bind(task_position as u32)
                .bind(*block_id)
                .execute(&mut **tx)
                .await?;
        }
    }
    for block_id in meanings {
        sqlx::query(
            "INSERT IGNORE INTO block_progress(user_id, block_id, current_weight) SELECT ?, b.block_id, b.base_weight
            FROM blocks b
            WHERE b.block_id=?",
        )
            .bind(user_id)
            .bind(block_id)
            .execute(&mut **tx)
            .await?;
    }
    Ok(module_id)
}
