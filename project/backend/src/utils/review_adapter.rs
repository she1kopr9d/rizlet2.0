use crate::utils::study_state::StudyState;
use crate::{
    common::error::ServiceError, repositories::review::LockedReview,
    utils::math_model::ReviewSchedule,
};
use chrono::NaiveDate;
use rust_decimal::{Decimal, prelude::ToPrimitive};

pub struct ReviewProgressAdapter;

pub struct ReviewProgressUpdate {
    pub state: &'static str,
    pub ease_factor: Decimal,
    pub cycle_count: u32,
    pub interval_days: u32,
    pub due_date: NaiveDate,
}

impl ReviewProgressAdapter {
    pub fn from_storage(item: &LockedReview) -> Result<ReviewSchedule, ServiceError> {
        let ease_factor = item
            .ease_factor
            .to_f64()
            .ok_or_else(|| ServiceError::Internal("Некорректный ease_factor повторения".into()))?;
        let mature = match item.state.as_str() {
            "FREE" => false,
            "MATURE" => true,
            _ => return Err(ServiceError::Conflict("Смысл больше не ожидает повторения")),
        };
        Ok(ReviewSchedule {
            ease_factor,
            cycle_count: item.cycle_count,
            interval_days: item.interval_days,
            due_date: item.due_date,
            mature,
        })
    }

    pub fn to_storage(schedule: ReviewSchedule) -> Result<ReviewProgressUpdate, ServiceError> {
        let ease_factor = Decimal::from_f64_retain(schedule.ease_factor)
            .ok_or_else(|| ServiceError::Internal("Не удалось сохранить ease_factor".into()))?;
        Ok(ReviewProgressUpdate {
            state: if schedule.mature {
                StudyState::Mature
            } else {
                StudyState::Free
            }
            .as_str(),
            ease_factor,
            cycle_count: schedule.cycle_count,
            interval_days: schedule.interval_days,
            due_date: schedule.due_date,
        })
    }
}
