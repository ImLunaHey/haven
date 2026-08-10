use crate::{
    AppState, automation_conditions::conditions_match, automation_runtime::dispatch_automation,
    domain::AutomationTrigger, scene_engine::execute_scene,
};
use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, Timelike, Utc};
use sqlx::PgPool;
use std::collections::HashSet;

pub(crate) async fn schedule_engine(state: AppState) {
    let mut fired = HashSet::<(String, NaiveDate)>::new();
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(15));
    loop {
        tick.tick().await;
        let now = Utc::now();
        run_scene_schedules(&state, now, &mut fired).await;
        run_automation_schedules(&state, now, &mut fired).await;
    }
}

async fn run_scene_schedules(
    state: &AppState,
    now: DateTime<Utc>,
    fired: &mut HashSet<(String, NaiveDate)>,
) {
    let today = now.date_naive();
    let schedules = state.config.load().schedules.clone();
    for schedule in schedules.into_iter().filter(|schedule| schedule.enabled) {
        if !scheduled_time_matches(now, &schedule.time, &schedule.days) {
            continue;
        }
        let key = (schedule.id.clone(), today);
        if fired.contains(&key) {
            continue;
        }
        match reserve_run(state.pool.as_ref(), &schedule.id, today).await {
            Ok(false) => {
                fired.insert(key);
                continue;
            }
            Err(error) => {
                tracing::warn!(%error, schedule = %schedule.id, "could not reserve scheduled run");
                continue;
            }
            Ok(true) => {}
        }
        let scene = state
            .scenes
            .read()
            .await
            .iter()
            .find(|scene| scene.name.eq_ignore_ascii_case(&schedule.scene))
            .map(|scene| scene.id);
        if let Some(scene_id) = scene {
            let reason = format!(
                "The {} schedule reached {} UTC.",
                schedule.name, schedule.time
            );
            if execute_scene(state, scene_id, &reason).await.is_ok() {
                fired.insert(key);
            }
        } else {
            tracing::warn!(
                schedule = %schedule.id,
                scene = %schedule.scene,
                "scheduled scene was not found"
            );
        }
    }
}

async fn run_automation_schedules(
    state: &AppState,
    now: DateTime<Utc>,
    fired: &mut HashSet<(String, NaiveDate)>,
) {
    let today = now.date_naive();
    let automations = state.automations.read().await.clone();
    for automation in automations
        .into_iter()
        .filter(|automation| automation.enabled)
    {
        let AutomationTrigger::Time { time, days } = &automation.trigger else {
            continue;
        };
        if !scheduled_time_matches(now, time, days) {
            continue;
        }
        let schedule_id = format!("automation:{}", automation.id);
        let key = (schedule_id.clone(), today);
        if fired.contains(&key) {
            continue;
        }
        match reserve_run(state.pool.as_ref(), &schedule_id, today).await {
            Ok(false) => {
                fired.insert(key);
                continue;
            }
            Err(error) => {
                tracing::warn!(%error, automation = %automation.id, "could not reserve automation run");
                continue;
            }
            Ok(true) => {}
        }
        if conditions_match(state, &automation.conditions).await {
            let state = state.clone();
            let reason = format!("Its scheduled time reached {time} UTC.");
            tokio::spawn(async move {
                dispatch_automation(&state, &automation, "time", &reason).await;
            });
        }
        fired.insert(key);
    }
}

fn scheduled_time_matches(now: DateTime<Utc>, time: &str, days: &[String]) -> bool {
    let Ok(time) = NaiveTime::parse_from_str(time, "%H:%M") else {
        return false;
    };
    let weekday = now.weekday().to_string().to_lowercase();
    let weekday = &weekday[..3];
    time.hour() == now.hour()
        && time.minute() == now.minute()
        && (days.is_empty() || days.iter().any(|day| day.eq_ignore_ascii_case(weekday)))
}

async fn reserve_run(
    pool: Option<&PgPool>,
    schedule_id: &str,
    date: NaiveDate,
) -> Result<bool, sqlx::Error> {
    let Some(pool) = pool else {
        return Ok(true);
    };
    let result = sqlx::query(
        "INSERT INTO scheduled_runs (schedule_id,local_date) VALUES ($1,$2) ON CONFLICT DO NOTHING",
    )
    .bind(schedule_id)
    .bind(date)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn monday_at(hour: u32, minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 8, 10, hour, minute, 0)
            .single()
            .expect("valid Monday")
    }

    #[test]
    fn matching_time_accepts_every_day_when_days_are_empty() {
        assert!(scheduled_time_matches(monday_at(7, 30), "07:30", &[]));
    }

    #[test]
    fn matching_time_uses_case_insensitive_weekday_abbreviations() {
        assert!(scheduled_time_matches(
            monday_at(7, 30),
            "07:30",
            &["MON".into()]
        ));
        assert!(!scheduled_time_matches(
            monday_at(7, 30),
            "07:30",
            &["tue".into()]
        ));
    }

    #[test]
    fn malformed_or_different_times_do_not_match() {
        assert!(!scheduled_time_matches(monday_at(7, 30), "not-a-time", &[]));
        assert!(!scheduled_time_matches(monday_at(7, 30), "07:31", &[]));
    }
}
