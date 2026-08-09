use chrono::{Datelike, NaiveDate};

pub const PHASES: [&str; 8] = [
    "new_moon",
    "waxing_crescent",
    "first_quarter",
    "waxing_gibbous",
    "full_moon",
    "waning_gibbous",
    "last_quarter",
    "waning_crescent",
];

fn julian_day(date: NaiveDate) -> f64 {
    let mut year = date.year();
    let mut month = date.month() as i32;
    if month <= 2 {
        year -= 1;
        month += 12;
    }
    let correction = 2 - year.div_euclid(100) + year.div_euclid(400);
    (365.25 * (year + 4_716) as f64).floor()
        + (30.6001 * (month + 1) as f64).floor()
        + date.day() as f64
        + correction as f64
        - 1_524.5
}

pub fn phase_value(date: NaiveDate) -> f64 {
    let julian = julian_day(date);
    let delta = (julian - 2_382_148.0).powi(2) / (41_048_480.0 * 86_400.0);
    let centuries = (julian + delta - 2_451_545.0) / 36_525.0;
    let centuries_squared = centuries.powi(2);
    let centuries_cubed = centuries.powi(3);
    let elongation = (297.85 + 445_267.111_5 * centuries - 0.001_630_0 * centuries_squared
        + centuries_cubed / 545_868.0)
        .rem_euclid(360.0)
        .to_radians();
    let sun_anomaly = (357.53 + 35_999.050_3 * centuries)
        .rem_euclid(360.0)
        .to_radians();
    let moon_anomaly = (134.96
        + 477_198.867_6 * centuries
        + 0.008_997_0 * centuries_squared
        + centuries_cubed / 69_699.0)
        .rem_euclid(360.0)
        .to_radians();
    let corrected = (elongation.to_degrees() + 6.29 * moon_anomaly.sin()
        - 2.10 * sun_anomaly.sin()
        + 1.27 * (2.0 * elongation - moon_anomaly).sin()
        + 0.66 * (2.0 * elongation).sin())
    .rem_euclid(360.0)
    .trunc();
    (((corrected + 6.43) / 360.0) * 28.0).rem_euclid(28.0)
}

pub fn phase(date: NaiveDate) -> &'static str {
    let value = phase_value(date);
    if !(0.5..=27.5).contains(&value) {
        PHASES[0]
    } else if value < 6.5 {
        PHASES[1]
    } else if value < 7.5 {
        PHASES[2]
    } else if value < 13.5 {
        PHASES[3]
    } else if value < 14.5 {
        PHASES[4]
    } else if value < 20.5 {
        PHASES[5]
    } else if value < 21.5 {
        PHASES[6]
    } else {
        PHASES[7]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_known_2024_lunar_phases() {
        assert_eq!(
            phase(NaiveDate::from_ymd_opt(2024, 4, 8).expect("date")),
            "new_moon"
        );
        assert_eq!(
            phase(NaiveDate::from_ymd_opt(2024, 4, 15).expect("date")),
            "first_quarter"
        );
        assert_eq!(
            phase(NaiveDate::from_ymd_opt(2024, 4, 23).expect("date")),
            "full_moon"
        );
        assert_eq!(
            phase(NaiveDate::from_ymd_opt(2024, 5, 1).expect("date")),
            "last_quarter"
        );
    }

    #[test]
    fn values_are_always_in_the_home_assistant_style_range() {
        for year in 1900..=2100 {
            let value = phase_value(NaiveDate::from_ymd_opt(year, 1, 1).expect("date"));
            assert!((0.0..28.0).contains(&value));
        }
    }
}
