use crate::{SunHorizonState, SunOverview};
use anyhow::{Context, Result};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use solar_positioning::{Horizon, SunriseResult, spa, time::DeltaT};

#[derive(Clone, Copy)]
enum EventPart {
    Morning,
    Transit,
    Evening,
}

pub fn calculate(now: DateTime<Utc>, latitude: f64, longitude: f64) -> Result<SunOverview> {
    let delta_t = DeltaT::estimate_from_date_like(now).context("could not estimate delta T")?;
    let position = spa::solar_position(now, latitude, longitude, 0.0, delta_t, None)
        .context("could not calculate solar position")?;
    let later = spa::solar_position(
        now + Duration::seconds(30),
        latitude,
        longitude,
        0.0,
        delta_t,
        None,
    )
    .context("could not calculate solar direction")?;
    let next_dawn = next_event(
        now,
        latitude,
        longitude,
        delta_t,
        Horizon::CivilTwilight,
        EventPart::Morning,
    )?;
    let next_sunrise = next_event(
        now,
        latitude,
        longitude,
        delta_t,
        Horizon::SunriseSunset,
        EventPart::Morning,
    )?;
    let next_noon = next_event(
        now,
        latitude,
        longitude,
        delta_t,
        Horizon::SunriseSunset,
        EventPart::Transit,
    )?;
    let next_sunset = next_event(
        now,
        latitude,
        longitude,
        delta_t,
        Horizon::SunriseSunset,
        EventPart::Evening,
    )?;
    let next_dusk = next_event(
        now,
        latitude,
        longitude,
        delta_t,
        Horizon::CivilTwilight,
        EventPart::Evening,
    )?;
    let above_horizon = position.is_sun_up();

    Ok(SunOverview {
        generated_at: now,
        state: if above_horizon {
            SunHorizonState::AboveHorizon
        } else {
            SunHorizonState::BelowHorizon
        },
        elevation: round(position.elevation_angle()),
        azimuth: round(position.azimuth()),
        rising: later.elevation_angle() > position.elevation_angle(),
        next_dawn,
        next_sunrise,
        next_noon,
        next_sunset,
        next_dusk,
        next_midnight: next_solar_midnight(now, latitude, longitude, delta_t)?,
    })
}

fn next_event(
    now: DateTime<Utc>,
    latitude: f64,
    longitude: f64,
    delta_t: f64,
    horizon: Horizon,
    part: EventPart,
) -> Result<Option<DateTime<Utc>>> {
    let mut next = None;
    for offset in -1..=370 {
        let Some(date) = now.date_naive().checked_add_signed(Duration::days(offset)) else {
            continue;
        };
        let result = solar_day(date, latitude, longitude, delta_t, horizon)?;
        let candidate = event_part(&result, part);
        if let Some(candidate) = candidate.filter(|candidate| *candidate > now) {
            next = Some(next.map_or(candidate, |current: DateTime<Utc>| current.min(candidate)));
        }
        if next.is_some() && offset > 1 {
            break;
        }
    }
    Ok(next)
}

fn next_solar_midnight(
    now: DateTime<Utc>,
    latitude: f64,
    longitude: f64,
    delta_t: f64,
) -> Result<Option<DateTime<Utc>>> {
    let mut transits = Vec::new();
    for offset in -2..=4 {
        let Some(date) = now.date_naive().checked_add_signed(Duration::days(offset)) else {
            continue;
        };
        let result = solar_day(date, latitude, longitude, delta_t, Horizon::SunriseSunset)?;
        transits.push(*result.transit());
    }
    transits.sort_unstable();
    transits.dedup();
    Ok(transits.windows(2).find_map(|pair| {
        let midpoint = pair[0] + (pair[1] - pair[0]) / 2;
        (midpoint > now).then_some(midpoint)
    }))
}

fn solar_day(
    date: NaiveDate,
    latitude: f64,
    longitude: f64,
    delta_t: f64,
    horizon: Horizon,
) -> Result<SunriseResult<DateTime<Utc>>> {
    let noon = date
        .and_hms_opt(12, 0, 0)
        .context("could not construct solar calculation date")?
        .and_utc();
    spa::sunrise_sunset_for_horizon(noon, latitude, longitude, delta_t, horizon)
        .context("could not calculate solar events")
}

fn event_part(result: &SunriseResult<DateTime<Utc>>, part: EventPart) -> Option<DateTime<Utc>> {
    match (result, part) {
        (SunriseResult::RegularDay { sunrise, .. }, EventPart::Morning) => Some(*sunrise),
        (SunriseResult::RegularDay { sunset, .. }, EventPart::Evening) => Some(*sunset),
        (_, EventPart::Transit) => Some(*result.transit()),
        _ => None,
    }
}

fn round(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_complete_london_summer_ephemeris() {
        let now = "2024-06-21T12:00:00Z"
            .parse::<DateTime<Utc>>()
            .expect("valid date");
        let sun = calculate(now, 51.5074, -0.1278).expect("solar state");

        assert_eq!(sun.state, SunHorizonState::AboveHorizon);
        assert!((61.0..=63.0).contains(&sun.elevation));
        assert!((175.0..=190.0).contains(&sun.azimuth));
        assert!(sun.next_dawn.is_some_and(|event| event > now));
        assert!(sun.next_sunrise.is_some_and(|event| event > now));
        assert!(sun.next_noon.is_some_and(|event| event > now));
        assert!(sun.next_sunset.is_some_and(|event| event > now));
        assert!(sun.next_dusk.is_some_and(|event| event > now));
        assert!(sun.next_midnight.is_some_and(|event| event > now));
    }

    #[test]
    fn reports_below_horizon_at_night() {
        let now = "2024-01-15T03:00:00Z"
            .parse::<DateTime<Utc>>()
            .expect("valid date");
        let sun = calculate(now, 51.5074, -0.1278).expect("solar state");
        assert_eq!(sun.state, SunHorizonState::BelowHorizon);
        assert!(sun.rising);
    }

    #[test]
    fn handles_polar_days_without_inventing_events() {
        let now = "2024-06-21T12:00:00Z"
            .parse::<DateTime<Utc>>()
            .expect("valid date");
        let sun = calculate(now, 89.0, 0.0).expect("polar solar state");
        assert_eq!(sun.state, SunHorizonState::AboveHorizon);
        assert!(sun.next_noon.is_some());
    }
}
