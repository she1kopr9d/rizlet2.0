use crate::models::user::ActivityDay;
use chrono::{Datelike, NaiveDate, NaiveDateTime};

pub const MONTHLY_SKIPS: u32 = 3;

#[derive(sqlx::FromRow)]
pub struct ActivityEvent {
    pub happened_at: NaiveDateTime,
    // None означает завершённый урок, Some — результат экзамена.
    pub exam_passed: Option<bool>,
}

pub struct Activity {
    pub days: Vec<ActivityDay>,
    pub current: u32,
    pub maximum: u32,
    pub skips_left: u32,
    pub last_lesson_date: Option<NaiveDate>,
}

impl Activity {
    fn close_day(&mut self, day: NaiveDate) {
        if self.current > 0 && self.last_lesson_date != Some(day) {
            if self.skips_left == 0 {
                self.current = 0;
            } else {
                self.skips_left -= 1;
            }
        }
        // Пропуск последнего дня месяца относится к старому месяцу.
        if day.succ_opt().is_some_and(|next| next.day() == 1) {
            self.skips_left = MONTHLY_SKIPS;
        }
    }

    fn record(&mut self, date: NaiveDate, exam: Option<bool>) {
        if exam == Some(false) {
            self.current = 0;
            return;
        }
        if self.days.last().is_none_or(|day| day.date != date) {
            self.days.push(ActivityDay {
                date,
                sessions: 0,
                passed_exams: 0,
            });
        }
        let day = self
            .days
            .last_mut()
            .expect("activity day was just inserted");
        day.sessions += 1;
        if exam == Some(true) {
            day.passed_exams += 1;
        } else if self.last_lesson_date != Some(date) {
            self.last_lesson_date = Some(date);
            self.current += 1;
            self.maximum = self.maximum.max(self.current);
        }
    }
}

// События упорядочены по времени завершения в UTC. Сегодняшний день ещё открыт.
pub fn calculate(events: Vec<ActivityEvent>, today: NaiveDate) -> Activity {
    let mut activity = Activity {
        days: Vec::new(),
        current: 0,
        maximum: 0,
        skips_left: MONTHLY_SKIPS,
        last_lesson_date: None,
    };
    let mut day = events
        .first()
        .map_or(today, |event| event.happened_at.date());
    for event in events {
        let date = event.happened_at.date();
        if date > today {
            break;
        }
        while day < date {
            activity.close_day(day);
            day += chrono::Duration::days(1);
        }
        activity.record(date, event.exam_passed);
    }
    while day < today {
        activity.close_day(day);
        day += chrono::Duration::days(1);
    }
    activity
        .days
        .retain(|day| today.signed_duration_since(day.date).num_days() <= 370);
    activity
}
