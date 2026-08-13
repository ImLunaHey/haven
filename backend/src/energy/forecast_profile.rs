use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Datelike, Timelike, Utc};
use chrono_tz::Tz;

#[derive(Default)]
pub(super) struct WeeklyProfile {
    slots: HashMap<(u32, u32), ProfileStats>,
    overall: Option<ProfileStats>,
    pub(super) learned_days: u32,
}

#[derive(Clone, Copy, Default)]
struct ProfileStats {
    sum: f64,
    sum_squares: f64,
    count: usize,
}

#[derive(Clone, Copy)]
pub(super) struct Prediction {
    pub(super) power_w: f64,
    pub(super) deviation_w: f64,
}

impl ProfileStats {
    fn add(&mut self, value: f64) {
        self.sum += value;
        self.sum_squares += value * value;
        self.count += 1;
    }

    fn average(self) -> f64 {
        self.sum / self.count.max(1) as f64
    }

    fn deviation(self) -> f64 {
        (self.sum_squares / self.count.max(1) as f64 - self.average().powi(2))
            .max(0.0)
            .sqrt()
    }
}

impl WeeklyProfile {
    pub(super) fn from_observations(
        observations: impl IntoIterator<Item = (DateTime<Utc>, f64)>,
        timezone: Tz,
    ) -> Self {
        let mut slots = HashMap::<(u32, u32), ProfileStats>::new();
        let mut days = HashSet::new();
        let mut overall = ProfileStats::default();
        for (timestamp, power_w) in observations {
            let local = timestamp.with_timezone(&timezone);
            let power_w = power_w.max(0.0);
            slots
                .entry((local.weekday().num_days_from_monday(), local.hour()))
                .or_default()
                .add(power_w);
            overall.add(power_w);
            days.insert(local.date_naive());
        }
        Self {
            slots,
            overall: (overall.count > 0).then_some(overall),
            learned_days: days.len().try_into().unwrap_or(u32::MAX),
        }
    }

    pub(super) fn prediction(
        &self,
        timestamp: DateTime<Utc>,
        current_power_w: f64,
        timezone: Tz,
    ) -> Prediction {
        let local = timestamp.with_timezone(&timezone);
        let stats = self
            .slots
            .get(&(local.weekday().num_days_from_monday(), local.hour()))
            .copied()
            .or(self.overall);
        let historical = stats.map(ProfileStats::average).unwrap_or(current_power_w);
        let learned_weight = (f64::from(self.learned_days) / 21.0).clamp(0.0, 1.0);
        let power_w =
            (historical * learned_weight + current_power_w * (1.0 - learned_weight)).max(0.0);
        let sparse_uncertainty = power_w * (1.0 - learned_weight) * 0.35;
        Prediction {
            power_w,
            deviation_w: stats
                .map(ProfileStats::deviation)
                .unwrap_or_default()
                .max(sparse_uncertainty),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn weekly_slots_preserve_repeating_household_patterns() {
        let monday = DateTime::parse_from_rfc3339("2026-08-10T18:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let observations = (0..4)
            .flat_map(|week| {
                [
                    (monday - Duration::weeks(week), 900.0),
                    (monday - Duration::weeks(week) + Duration::hours(1), 100.0),
                ]
            })
            .collect::<Vec<_>>();
        let profile = WeeklyProfile::from_observations(observations, chrono_tz::UTC);
        assert!(
            profile.prediction(monday, 0.0, chrono_tz::UTC).power_w
                > profile
                    .prediction(monday + Duration::hours(1), 0.0, chrono_tz::UTC)
                    .power_w
        );
    }

    #[test]
    fn sparse_profiles_keep_a_visible_uncertainty_range() {
        let now = Utc::now();
        let profile = WeeklyProfile::from_observations([(now, 100.0)], chrono_tz::UTC);
        assert!(profile.prediction(now, 100.0, chrono_tz::UTC).deviation_w > 0.0);
    }
}
