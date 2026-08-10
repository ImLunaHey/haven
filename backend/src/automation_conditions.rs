use crate::{
    AppState, config,
    domain::{AutomationCondition, CapabilityKind, CapabilityValue, ComparisonOperator},
};
use chrono::{DateTime, Duration, NaiveTime, Utc};
use sunrise::{Coordinates, SolarDay, SolarEvent};

pub(crate) async fn conditions_match(state: &AppState, conditions: &[AutomationCondition]) -> bool {
    let home = state.home.read().await;
    let mode = state.context.read().await.mode.clone();
    let now = Utc::now();
    let household = state.config.load().household.clone();
    conditions.iter().all(|condition| match condition {
        AutomationCondition::Comparison {
            capability_id,
            operator,
            value,
        } => {
            let current = home
                .rooms
                .iter()
                .flat_map(|room| &room.devices)
                .flat_map(|device| &device.capabilities)
                .find(|capability| capability.id == *capability_id)
                .map(|capability| &capability.value);
            direct_comparison_matches(current, operator, value)
        }
        AutomationCondition::CapabilityComparison {
            left_capability_id,
            operator,
            right_capability_id,
            margin,
        } => {
            let value = |id| {
                home.rooms
                    .iter()
                    .flat_map(|room| &room.devices)
                    .flat_map(|device| &device.capabilities)
                    .find(|capability| capability.id == id)
                    .and_then(|capability| capability.value.number())
            };
            value(*left_capability_id)
                .zip(value(*right_capability_id))
                .is_some_and(|(left, right)| {
                    capability_comparison_matches(left, operator, right, *margin)
                })
        }
        AutomationCondition::RoomOccupancy { room_id, occupied } => home
            .rooms
            .iter()
            .find(|room| room.id == *room_id)
            .is_some_and(|room| {
                room.devices
                    .iter()
                    .flat_map(|device| &device.capabilities)
                    .filter(|capability| {
                        matches!(
                            capability.kind,
                            CapabilityKind::Occupancy | CapabilityKind::Presence
                        )
                    })
                    .any(|capability| capability.value.boolean().unwrap_or(false) == *occupied)
            }),
        AutomationCondition::TimeRange { start, end } => time_range_matches(now, start, end),
        AutomationCondition::HouseholdMode { mode: expected } => *expected == mode,
        AutomationCondition::SunBelowHorizon { offset_minutes } => {
            sun_below_horizon(&household, now, *offset_minutes)
        }
    })
}

fn direct_comparison_matches(
    current: Option<&CapabilityValue>,
    operator: &ComparisonOperator,
    expected: &CapabilityValue,
) -> bool {
    match (current, operator, expected) {
        (
            Some(CapabilityValue::Number(left)),
            ComparisonOperator::GreaterThan,
            CapabilityValue::Number(right),
        ) => left > right,
        (
            Some(CapabilityValue::Number(left)),
            ComparisonOperator::LessThan,
            CapabilityValue::Number(right),
        ) => left < right,
        (Some(left), ComparisonOperator::Equal, right) => left == right,
        (Some(left), ComparisonOperator::NotEqual, right) => left != right,
        _ => false,
    }
}

fn time_range_matches(now: DateTime<Utc>, start: &str, end: &str) -> bool {
    let range = NaiveTime::parse_from_str(start, "%H:%M")
        .and_then(|start| NaiveTime::parse_from_str(end, "%H:%M").map(|end| (start, end)));
    range.is_ok_and(|(start, end)| {
        if start <= end {
            now.time() >= start && now.time() <= end
        } else {
            now.time() >= start || now.time() <= end
        }
    })
}

fn sun_below_horizon(
    household: &config::HouseholdConfig,
    now: DateTime<Utc>,
    offset_minutes: i32,
) -> bool {
    let (Some(latitude), Some(longitude)) = (household.latitude, household.longitude) else {
        return false;
    };
    let Some(coordinates) = Coordinates::new(latitude, longitude) else {
        return false;
    };
    let solar_day = SolarDay::new(coordinates, now.date_naive());
    let offset = Duration::minutes(i64::from(offset_minutes));
    let (Some(sunrise), Some(sunset)) = (
        solar_day.event_time(SolarEvent::Sunrise),
        solar_day.event_time(SolarEvent::Sunset),
    ) else {
        return false;
    };
    now < sunrise + offset || now >= sunset + offset
}

fn capability_comparison_matches(
    left: f64,
    operator: &ComparisonOperator,
    right: f64,
    margin: f64,
) -> bool {
    if !left.is_finite() || !right.is_finite() || !margin.is_finite() || margin < 0.0 {
        return false;
    }
    match operator {
        ComparisonOperator::GreaterThan => left > right + margin,
        ComparisonOperator::LessThan => left < right - margin,
        ComparisonOperator::Equal => (left - right).abs() <= margin,
        ComparisonOperator::NotEqual => (left - right).abs() > margin,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed;
    use chrono::TimeZone;

    #[test]
    fn solar_condition_tracks_real_sunset_instead_of_a_fixed_hour() {
        let household = config::HouseholdConfig {
            latitude: Some(51.5074),
            longitude: Some(-0.1278),
            ..Default::default()
        };
        let midday = Utc
            .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
            .single()
            .expect("valid midday");
        let night = Utc
            .with_ymd_and_hms(2026, 8, 9, 22, 0, 0)
            .single()
            .expect("valid night");
        assert!(!sun_below_horizon(&household, midday, 0));
        assert!(sun_below_horizon(&household, night, 0));
    }

    #[test]
    fn capability_comparisons_apply_a_minimum_margin() {
        assert!(capability_comparison_matches(
            19.5,
            &ComparisonOperator::LessThan,
            22.0,
            2.0
        ));
        assert!(!capability_comparison_matches(
            20.5,
            &ComparisonOperator::LessThan,
            22.0,
            2.0
        ));
        assert!(capability_comparison_matches(
            24.5,
            &ComparisonOperator::GreaterThan,
            22.0,
            2.0
        ));
    }

    #[test]
    fn equality_uses_margin_as_tolerance() {
        assert!(capability_comparison_matches(
            21.8,
            &ComparisonOperator::Equal,
            22.0,
            0.25
        ));
        assert!(capability_comparison_matches(
            21.5,
            &ComparisonOperator::NotEqual,
            22.0,
            0.25
        ));
        assert!(!capability_comparison_matches(
            21.5,
            &ComparisonOperator::LessThan,
            22.0,
            f64::NAN
        ));
    }

    #[test]
    fn multiple_conditions_must_all_match() {
        let home = seed::seed().0;
        let capabilities = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .flat_map(|device| &device.capabilities)
            .filter_map(|capability| {
                capability
                    .value
                    .number()
                    .map(|value| (capability.id, value))
            })
            .take(2)
            .collect::<Vec<_>>();
        let matches = |thresholds: &[(uuid::Uuid, f64)]| {
            thresholds.iter().all(|(capability_id, right)| {
                let current = home
                    .rooms
                    .iter()
                    .flat_map(|room| &room.devices)
                    .flat_map(|device| &device.capabilities)
                    .find(|capability| capability.id == *capability_id)
                    .map(|capability| &capability.value);
                direct_comparison_matches(
                    current,
                    &ComparisonOperator::GreaterThan,
                    &CapabilityValue::Number(*right),
                )
            })
        };
        let mut thresholds = capabilities
            .iter()
            .map(|(id, value)| (*id, value - 1.0))
            .collect::<Vec<_>>();
        assert!(matches(&thresholds));
        thresholds[1].1 = f64::MAX;
        assert!(!matches(&thresholds));
    }
}
