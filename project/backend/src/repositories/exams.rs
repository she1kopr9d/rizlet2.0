use crate::utils::study_state::StudyState;
use crate::{
    models::learning::{
        ExamAnswerDetail, ExamAnswerOutcome, ExamAttempt, ExamAttemptHistory, ExamFinished,
        ExamState, ExamTask,
    },
    utils::math_model::{LearningModel, UserLearningSettings},
};
use chrono::NaiveDate;
use rust_decimal::{Decimal, prelude::ToPrimitive};
use sqlx::{MySql, MySqlConnection, MySqlPool, Transaction};

pub async fn state(db: &MySqlPool, user_id: u64, module_id: u64) -> sqlx::Result<ExamState> {
    let (module_title, threshold, lesson_count, avg_time, time_factor, iterations): (
        String,
        Decimal,
        i64,
        Decimal,
        Decimal,
        u8,
    ) = sqlx::query_as(
        "SELECT m.title,e.pass_threshold,
            (SELECT COUNT(*) FROM lessons l WHERE l.module_id=m.module_id),
            m.avg_time_sec,m.time_factor,m.iterations
        FROM modules m JOIN exams e USING(module_id)
        WHERE m.module_id=? AND m.user_id=?",
    )
    .bind(module_id)
    .bind(user_id)
    .fetch_one(db)
    .await?;
    let completed_lesson_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM lessons l
        JOIN lesson_completions c ON c.lesson_id=l.lesson_id AND c.user_id=?
        WHERE l.module_id=?",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_one(db)
    .await?;
    let is_passed: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM study_sessions
        WHERE user_id=? AND exam_module_id=? AND finished_at IS NOT NULL AND passed=1)",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_one(db)
    .await?;
    let active_session: Option<u64> = sqlx::query_scalar(
        "SELECT session_id FROM study_sessions
        WHERE user_id=? AND exam_module_id=? AND finished_at IS NULL
        ORDER BY session_id DESC LIMIT 1",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_optional(db)
    .await?;
    let ready_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM blocks target_block
        JOIN cards card USING(card_id)
        JOIN module_decks md USING(deck_id)
        JOIN block_progress progress ON progress.block_id=target_block.block_id AND progress.user_id=?
        WHERE md.module_id=? AND target_block.position=2 AND progress.state='READY'",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_one(db)
    .await?;
    let meaning_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM blocks target_block
        JOIN cards card USING(card_id)
        JOIN module_decks md USING(deck_id)
        WHERE md.module_id=? AND target_block.position=2",
    )
    .bind(module_id)
    .fetch_one(db)
    .await?;
    let latest_result = if active_session.is_none() {
        let session_id: Option<u64> = sqlx::query_scalar(
            "SELECT session_id FROM study_sessions
            WHERE user_id=? AND exam_module_id=? AND finished_at IS NOT NULL
            ORDER BY session_id DESC LIMIT 1",
        )
        .bind(user_id)
        .bind(module_id)
        .fetch_optional(db)
        .await?;
        match session_id {
            Some(id) => {
                let mut conn = db.acquire().await?;
                Some(load_result(&mut conn, user_id, module_id, id).await?)
            }
            None => None,
        }
    } else {
        None
    };
    let attempt = match active_session {
        Some(session_id) => {
            let mut conn = db.acquire().await?;
            Some(load_attempt(&mut conn, user_id, module_id, session_id).await?)
        }
        None => None,
    };
    let settings = UserLearningSettings {
        avg_time_sec: avg_time.to_f64().unwrap_or_default(),
        time_factor: time_factor.to_f64().unwrap_or_default(),
        iterations,
        pass_threshold: threshold.to_f64().unwrap_or_default(),
    };
    let _model = LearningModel::from_settings(settings).map_err(invalid_data)?;
    let can_start = attempt.is_none()
        && latest_result.as_ref().is_none_or(|result| !result.passed)
        && completed_lesson_count == lesson_count
        && lesson_count > 0
        && ready_count == meaning_count
        && meaning_count > 0;
    Ok(ExamState {
        module_id,
        module_title,
        pass_threshold: threshold.to_f64().unwrap_or_default(),
        lesson_count: lesson_count as usize,
        completed_lesson_count: completed_lesson_count as usize,
        can_start,
        is_passed,
        attempt,
        latest_result,
    })
}

pub async fn start(db: &MySqlPool, user_id: u64, module_id: u64) -> sqlx::Result<ExamAttempt> {
    let mut tx = db.begin().await?;
    sqlx::query("SELECT module_id FROM modules WHERE module_id=? AND user_id=? FOR UPDATE")
        .bind(module_id)
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await?;
    let active: Option<u64> = sqlx::query_scalar(
        "SELECT session_id FROM study_sessions
        WHERE user_id=? AND exam_module_id=? AND finished_at IS NULL
        ORDER BY session_id DESC LIMIT 1 FOR UPDATE",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(session_id) = active {
        let attempt = load_attempt(&mut *tx, user_id, module_id, session_id).await?;
        tx.commit().await?;
        return Ok(attempt);
    }
    let passed: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM study_sessions
        WHERE user_id=? AND exam_module_id=? AND finished_at IS NOT NULL AND passed=1)",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_one(&mut *tx)
    .await?;
    if passed {
        return Err(sqlx::Error::Protocol("Exam already passed".into()));
    }
    let (lesson_count, completed_count): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), CAST(COALESCE(SUM(EXISTS(
            SELECT 1 FROM lesson_completions c
            WHERE c.user_id=? AND c.lesson_id=l.lesson_id
        )),0) AS SIGNED) FROM lessons l WHERE l.module_id=?",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_one(&mut *tx)
    .await?;
    if lesson_count == 0 || completed_count != lesson_count {
        return Err(sqlx::Error::Protocol(
            "All lessons must be completed before the exam".into(),
        ));
    }
    let not_ready: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM blocks target_block
            JOIN cards card USING(card_id)
            JOIN module_decks md USING(deck_id)
            LEFT JOIN block_progress progress
              ON progress.block_id=target_block.block_id AND progress.user_id=?
            WHERE md.module_id=? AND target_block.position=2
              AND (progress.block_id IS NULL OR progress.state<>'READY')
        )",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_one(&mut *tx)
    .await?;
    if not_ready {
        return Err(sqlx::Error::Protocol(
            "Every meaning must be ready for the exam".into(),
        ));
    }
    let tasks = load_tasks(&mut *tx, module_id).await?;
    if tasks.is_empty() {
        return Err(sqlx::Error::Protocol("Module has no exam questions".into()));
    }
    let session_id = sqlx::query(
        "INSERT INTO study_sessions(user_id,exam_module_id,legacy_exercises) VALUES (?,?,0)",
    )
    .bind(user_id)
    .bind(module_id)
    .execute(&mut *tx)
    .await?
    .last_insert_id();
    tx.commit().await?;
    Ok(ExamAttempt {
        session_id,
        tasks,
        answered_positions: Vec::new(),
    })
}

pub async fn history(
    db: &MySqlPool,
    user_id: u64,
    module_id: u64,
    page: crate::common::pagination::Pagination,
) -> sqlx::Result<Vec<ExamAttemptHistory>> {
    let rows: Vec<(u64, chrono::NaiveDateTime, chrono::NaiveDateTime)> = sqlx::query_as(
        "SELECT session_id,started_at,finished_at FROM study_sessions
        WHERE user_id=? AND exam_module_id=? AND finished_at IS NOT NULL
        ORDER BY started_at DESC,session_id DESC LIMIT ? OFFSET ?",
    )
    .bind(user_id)
    .bind(module_id)
    .bind(page.limit())
    .bind(page.offset())
    .fetch_all(db)
    .await?;
    let mut result = Vec::with_capacity(rows.len());
    for (session_id, started_at, finished_at) in rows {
        let mut conn = db.acquire().await?;
        result.push(ExamAttemptHistory {
            started_at: started_at.and_utc(),
            finished_at: finished_at.and_utc(),
            result: load_result(&mut conn, user_id, module_id, session_id).await?,
        });
    }
    Ok(result)
}

pub async fn answer(
    db: &MySqlPool,
    user_id: u64,
    module_id: u64,
    position: u32,
    response_text: &str,
    elapsed_sec: f64,
) -> sqlx::Result<ExamAnswerOutcome> {
    let mut tx = db.begin().await?;
    let (threshold, avg_time, time_factor, iterations): (Decimal, Decimal, Decimal, u8) =
        sqlx::query_as(
            "SELECT e.pass_threshold,m.avg_time_sec,m.time_factor,m.iterations
            FROM modules m JOIN exams e USING(module_id)
            WHERE m.module_id=? AND m.user_id=? FOR UPDATE",
        )
        .bind(module_id)
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await?;
    let session: Option<(u64, Option<chrono::NaiveDateTime>)> = sqlx::query_as(
        "SELECT session_id,finished_at FROM study_sessions
        WHERE user_id=? AND exam_module_id=?
        ORDER BY session_id DESC LIMIT 1 FOR UPDATE",
    )
    .bind(user_id)
    .bind(module_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((session_id, finished_at)) = session else {
        return Err(sqlx::Error::RowNotFound);
    };
    let tasks = load_tasks(&mut *tx, module_id).await?;
    let Some(task) = tasks.iter().find(|task| task.position == position) else {
        return Err(sqlx::Error::RowNotFound);
    };
    if let Some((saved_block_id, saved_text, saved_correct, saved_quality, saved_elapsed)) =
        sqlx::query_as::<_, (u64, String, bool, Decimal, Decimal)>(
            "SELECT block_id,response_text,is_correct,quality,elapsed_sec
            FROM answers WHERE session_id=? AND sequence_no=?",
        )
        .bind(session_id)
        .bind(position)
        .fetch_optional(&mut *tx)
        .await?
    {
        if saved_block_id != task.block_id || saved_text != response_text {
            return Err(sqlx::Error::Protocol("Exam answer already recorded".into()));
        }
        let result = if finished_at.is_some() {
            Some(load_result(&mut *tx, user_id, module_id, session_id).await?)
        } else {
            None
        };
        tx.commit().await?;
        return Ok(ExamAnswerOutcome {
            correct_answer: task.correct_answer.clone(),
            is_correct: saved_correct,
            elapsed_sec: saved_elapsed.to_f64().unwrap_or_default(),
            quality: saved_quality.to_f64().unwrap_or_default(),
            newly_finished: false,
            result,
        });
    }
    if finished_at.is_some() {
        return Err(sqlx::Error::Protocol(
            "Exam attempt is already finished".into(),
        ));
    }
    let answered: Vec<u32> = sqlx::query_scalar(
        "SELECT sequence_no FROM answers WHERE session_id=? ORDER BY sequence_no",
    )
    .bind(session_id)
    .fetch_all(&mut *tx)
    .await?;
    let expected = answered.last().copied().unwrap_or(0) + 1;
    if position != expected {
        return Err(sqlx::Error::Protocol(
            "Answer exam questions in order".into(),
        ));
    }
    let context = UserLearningSettings {
        avg_time_sec: avg_time.to_f64().unwrap_or_default(),
        time_factor: time_factor.to_f64().unwrap_or_default(),
        iterations,
        pass_threshold: threshold.to_f64().unwrap_or_default(),
    };
    let model = LearningModel::from_settings(context).map_err(invalid_data)?;
    let correct = crate::utils::exercises::answers_match(response_text, &task.correct_answer, true);
    let quality = model
        .answer_quality(correct, elapsed_sec, 1.0)
        .map_err(invalid_data)?;
    sqlx::query(
        "INSERT INTO answers(session_id,sequence_no,block_id,response_text,elapsed_sec,is_correct,quality,weight_used)
        VALUES (?,?,?,?,?,?,?,1.0)",
    )
    .bind(session_id)
    .bind(position)
    .bind(task.block_id)
    .bind(response_text)
    .bind(elapsed_sec)
    .bind(correct)
    .bind(quality)
    .execute(&mut *tx)
    .await?;
    let answered_count = answered.len() + 1;
    let result = if answered_count == tasks.len() {
        let qualities: Vec<Decimal> = sqlx::query_scalar(
            "SELECT quality FROM answers WHERE session_id=? ORDER BY sequence_no",
        )
        .bind(session_id)
        .fetch_all(&mut *tx)
        .await?;
        let qualities = qualities
            .iter()
            .map(|quality| quality.to_f64().unwrap_or_default())
            .collect::<Vec<_>>();
        let exam_result = model
            .exam_result(&qualities, tasks.len())
            .map_err(invalid_data)?;
        sqlx::query(
            "UPDATE study_sessions SET finished_at=UTC_TIMESTAMP(3),passed=?
            WHERE session_id=? AND finished_at IS NULL",
        )
        .bind(exam_result.passed)
        .bind(session_id)
        .execute(&mut *tx)
        .await?;
        let block_ids = tasks.iter().map(|task| task.block_id).collect::<Vec<_>>();
        let event = ExamFinishedEvent {
            user_id,
            module_id,
            passed: exam_result.passed,
            model: &model,
            block_ids: &block_ids,
        };
        // Both observers participate in the transaction that closes the exam.
        for observer in EXAM_OBSERVERS {
            observer.on_finished(&mut tx, &event).await?;
        }
        Some(load_result(&mut *tx, user_id, module_id, session_id).await?)
    } else {
        None
    };
    tx.commit().await?;
    Ok(ExamAnswerOutcome {
        correct_answer: task.correct_answer.clone(),
        is_correct: correct,
        elapsed_sec,
        quality,
        newly_finished: result.is_some(),
        result,
    })
}

async fn load_tasks(executor: &mut MySqlConnection, module_id: u64) -> sqlx::Result<Vec<ExamTask>> {
    let rows: Vec<(u64, String, String)> = sqlx::query_as(
        "SELECT target_block.block_id,source_asset.body,target_asset.body
        FROM module_decks md
        JOIN cards card USING(deck_id)
        JOIN blocks target_block ON target_block.card_id=card.card_id AND target_block.position=2
        JOIN blocks source_block ON source_block.card_id=card.card_id AND source_block.position=1
        JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
        JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
        WHERE md.module_id=? AND source_asset.kind='TEXT' AND target_asset.kind='TEXT'
        ORDER BY card.position",
    )
    .bind(module_id)
    .fetch_all(&mut *executor)
    .await?;
    Ok(rows
        .into_iter()
        .enumerate()
        .map(|(index, (block_id, prompt, correct_answer))| ExamTask {
            position: index as u32 + 1,
            block_id,
            prompt,
            correct_answer,
        })
        .collect())
}

async fn load_attempt(
    executor: &mut MySqlConnection,
    user_id: u64,
    module_id: u64,
    session_id: u64,
) -> sqlx::Result<ExamAttempt> {
    let tasks = load_tasks(executor, module_id).await?;
    let answered_positions = sqlx::query_scalar(
        "SELECT sequence_no FROM answers WHERE session_id=? ORDER BY sequence_no",
    )
    .bind(session_id)
    .fetch_all(&mut *executor)
    .await?;
    let _: u64 =
        sqlx::query_scalar("SELECT module_id FROM modules WHERE module_id=? AND user_id=?")
            .bind(module_id)
            .bind(user_id)
            .fetch_one(&mut *executor)
            .await?;
    Ok(ExamAttempt {
        session_id,
        tasks,
        answered_positions,
    })
}

async fn load_result(
    executor: &mut MySqlConnection,
    user_id: u64,
    module_id: u64,
    session_id: u64,
) -> sqlx::Result<ExamFinished> {
    let (passed, threshold): (bool, Decimal) = sqlx::query_as(
        "SELECT s.passed,e.pass_threshold FROM study_sessions s
        JOIN exams e ON e.module_id=s.exam_module_id
        WHERE s.session_id=? AND s.user_id=? AND s.exam_module_id=? AND s.finished_at IS NOT NULL",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(module_id)
    .fetch_one(&mut *executor)
    .await?;
    let rows: Vec<(u32, String, Option<String>, String, bool, Decimal, Decimal)> =
        sqlx::query_as(
            "SELECT a.sequence_no,source_asset.body,a.response_text,target_asset.body,
                a.is_correct,a.elapsed_sec,a.quality
            FROM answers a
            JOIN blocks target_block ON target_block.block_id=a.block_id AND target_block.position=2
            JOIN blocks source_block ON source_block.card_id=target_block.card_id AND source_block.position=1
            JOIN assets source_asset ON source_asset.asset_id=source_block.asset_id
            JOIN assets target_asset ON target_asset.asset_id=target_block.asset_id
            WHERE a.session_id=? ORDER BY a.sequence_no",
        )
        .bind(session_id)
        .fetch_all(&mut *executor)
        .await?;
    let answers = rows
        .into_iter()
        .map(
            |(sequence_no, term, response, correct_answer, is_correct, elapsed_sec, quality)| {
                ExamAnswerDetail {
                    sequence_no,
                    term,
                    response_text: response.unwrap_or_default(),
                    correct_answer,
                    is_correct,
                    elapsed_sec: elapsed_sec.to_f64().unwrap_or_default(),
                    quality: quality.to_f64().unwrap_or_default(),
                }
            },
        )
        .collect::<Vec<_>>();
    let sum_quality: f64 = answers.iter().map(|answer| answer.quality).sum();
    let total = answers.len();
    let due_date: Option<NaiveDate> = if passed {
        sqlx::query_scalar(
            "SELECT MIN(progress.due_date) FROM block_progress progress
            JOIN answers a ON a.block_id=progress.block_id
            WHERE a.session_id=? AND progress.user_id=?",
        )
        .bind(session_id)
        .bind(user_id)
        .fetch_one(&mut *executor)
        .await?
    } else {
        None
    };
    Ok(ExamFinished {
        session_id,
        score: if total == 0 {
            0.0
        } else {
            sum_quality / (5.0 * total as f64)
        },
        passed,
        pass_threshold: threshold.to_f64().unwrap_or_default(),
        correct: answers.iter().filter(|answer| answer.is_correct).count(),
        total,
        due_date,
        answers,
    })
}

struct ExamFinishedEvent<'a> {
    user_id: u64,
    module_id: u64,
    passed: bool,
    model: &'a LearningModel,
    block_ids: &'a [u64],
}

#[async_trait::async_trait]
trait ExamObserver: Sync {
    async fn on_finished(
        &self,
        tx: &mut Transaction<'_, MySql>,
        event: &ExamFinishedEvent<'_>,
    ) -> sqlx::Result<()>;
}
struct UpdateProgress;
struct UpdateExamStreak;
const EXAM_OBSERVERS: &[&dyn ExamObserver] = &[&UpdateProgress, &UpdateExamStreak];

#[async_trait::async_trait]
impl ExamObserver for UpdateProgress {
    async fn on_finished(
        &self,
        tx: &mut Transaction<'_, MySql>,
        event: &ExamFinishedEvent<'_>,
    ) -> sqlx::Result<()> {
        let user_id = event.user_id;
        let next = StudyState::Ready.after_exam(event.passed).as_str();
        if event.passed {
            let today: NaiveDate = sqlx::query_scalar("SELECT CURDATE()")
                .fetch_one(&mut **tx)
                .await?;
            let initial_review = event.model.initial_review(today).map_err(invalid_data)?;
            for block_id in event.block_ids {
                sqlx::query(
                    "UPDATE block_progress SET state=?,ease_factor=?,cycle_count=?,
                        interval_days=?,due_date=?
                    WHERE user_id=? AND block_id=? AND state='READY'",
                )
                .bind(next)
                .bind(initial_review.ease_factor)
                .bind(initial_review.cycle_count)
                .bind(initial_review.interval_days)
                .bind(initial_review.due_date)
                .bind(user_id)
                .bind(block_id)
                .execute(&mut **tx)
                .await?;
            }
        } else {
            for block_id in event.block_ids {
                sqlx::query(
                    "UPDATE block_progress SET state=?
                    WHERE user_id=? AND block_id=? AND state='READY'",
                )
                .bind(next)
                .bind(user_id)
                .bind(block_id)
                .execute(&mut **tx)
                .await?;
            }
            sqlx::query(
                "DELETE FROM lesson_completions WHERE user_id=? AND lesson_id IN (
                    SELECT lesson_id FROM lessons WHERE module_id=?
                )",
            )
            .bind(user_id)
            .bind(event.module_id)
            .execute(&mut **tx)
            .await?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl ExamObserver for UpdateExamStreak {
    async fn on_finished(
        &self,
        tx: &mut Transaction<'_, MySql>,
        event: &ExamFinishedEvent<'_>,
    ) -> sqlx::Result<()> {
        sqlx::query(
            "UPDATE user_stats
            SET max_exam_streak=GREATEST(max_exam_streak,IF(?,exam_streak+1,exam_streak)),
                exam_streak=IF(?,exam_streak+1,0)
            WHERE user_id=?",
        )
        .bind(event.passed)
        .bind(event.passed)
        .bind(event.user_id)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}

fn invalid_data(error: impl std::fmt::Display) -> sqlx::Error {
    sqlx::Error::Decode(std::io::Error::other(error.to_string()).into())
}
