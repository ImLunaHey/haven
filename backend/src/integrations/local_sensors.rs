use crate::{
    config::{LocalSensorConfig, SeasonTrackingType},
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Context, Result};
use chrono::{DateTime, Datelike, TimeZone, Utc};
use std::time::Duration;
use sysinfo::System;

#[derive(Debug, Clone)]
pub struct LocalSensorDevice {
    pub address: String,
    pub name: String,
    pub protocol: String,
    pub manufacturer: String,
    pub model: String,
    pub observations: Vec<ObservedCapability>,
}

pub async fn sample(
    config: &LocalSensorConfig,
    latitude: Option<f64>,
    started_at: DateTime<Utc>,
) -> (Vec<LocalSensorDevice>, usize) {
    let mut devices = Vec::new();
    let mut failures = 0;

    if config.uptime {
        devices.push(text_device(
            "uptime:haven",
            "Haven uptime",
            "uptime",
            ("Haven", "Service uptime"),
            CapabilityKind::Timestamp,
            started_at.to_rfc3339(),
            vec![],
        ));
    }
    if config.local_ip {
        match local_ip().await {
            Ok(address) => devices.push(text_device(
                "local-ip:haven",
                "Local IP address",
                "local_ip",
                ("Haven", "Network route"),
                CapabilityKind::Text,
                address,
                vec![],
            )),
            Err(_) => failures += 1,
        }
    }
    if config.cpu_speed {
        match cpu_speed() {
            Some((speed, brand)) => devices.push(LocalSensorDevice {
                address: "cpu-speed:haven".into(),
                name: "CPU speed".into(),
                protocol: "cpuspeed".into(),
                manufacturer: "Haven".into(),
                model: brand,
                observations: vec![ObservedCapability {
                    name: None,
                    kind: CapabilityKind::Frequency,
                    value: CapabilityValue::Number(speed),
                    unit: Some("GHz".into()),
                    writable: false,
                    options: vec![],
                }],
            }),
            None => failures += 1,
        }
    }
    if config.season {
        match latitude.and_then(|latitude| season(Utc::now(), latitude, config.season_type)) {
            Some(value) => devices.push(text_device(
                "season:home",
                "Season",
                "season",
                (
                    "Haven",
                    match config.season_type {
                        SeasonTrackingType::Meteorological => "Meteorological season",
                        SeasonTrackingType::Astronomical => "Astronomical season",
                    },
                ),
                CapabilityKind::Enumeration,
                value.into(),
                vec![
                    "spring".into(),
                    "summer".into(),
                    "autumn".into(),
                    "winter".into(),
                ],
            )),
            None => failures += 1,
        }
    }
    if config.version {
        devices.push(text_device(
            "version:haven",
            "Haven version",
            "version",
            ("Haven", "Local installation"),
            CapabilityKind::Text,
            env!("CARGO_PKG_VERSION").into(),
            vec![],
        ));
    }
    for clock in &config.worldclocks {
        match clock.timezone.parse::<chrono_tz::Tz>() {
            Ok(timezone) => devices.push(text_device(
                &format!("worldclock:{}", clock.id),
                &clock.name,
                "worldclock",
                ("Worldclock", &clock.timezone),
                CapabilityKind::Text,
                Utc::now()
                    .with_timezone(&timezone)
                    .format(&clock.format)
                    .to_string(),
                vec![],
            )),
            Err(_) => failures += 1,
        }
    }
    (devices, failures)
}

fn text_device(
    address: &str,
    name: &str,
    protocol: &str,
    identity: (&str, &str),
    kind: CapabilityKind,
    value: String,
    options: Vec<String>,
) -> LocalSensorDevice {
    LocalSensorDevice {
        address: address.into(),
        name: name.into(),
        protocol: protocol.into(),
        manufacturer: identity.0.into(),
        model: identity.1.into(),
        observations: vec![ObservedCapability {
            name: None,
            kind,
            value: CapabilityValue::Text(value),
            unit: None,
            writable: false,
            options,
        }],
    }
}

async fn local_ip() -> Result<String> {
    let socket = tokio::net::UdpSocket::bind("0.0.0.0:0")
        .await
        .context("could not open local route probe")?;
    socket
        .connect("1.1.1.1:80")
        .await
        .context("could not select local route")?;
    Ok(socket
        .local_addr()
        .context("could not read local route")?
        .ip()
        .to_string())
}

fn cpu_speed() -> Option<(f64, String)> {
    let mut system = System::new();
    system.refresh_cpu_frequency();
    let cpus = system.cpus();
    if cpus.is_empty() {
        return None;
    }
    let frequency =
        cpus.iter().map(|cpu| cpu.frequency()).sum::<u64>() as f64 / cpus.len() as f64 / 1_000.0;
    (frequency.is_finite() && frequency > 0.0).then(|| (frequency, cpus[0].brand().to_owned()))
}

pub fn season(
    now: DateTime<Utc>,
    latitude: f64,
    tracking: SeasonTrackingType,
) -> Option<&'static str> {
    if latitude == 0.0 {
        return None;
    }
    let year = now.year();
    let boundaries = match tracking {
        SeasonTrackingType::Meteorological => [
            Utc.with_ymd_and_hms(year, 3, 1, 0, 0, 0).single()?,
            Utc.with_ymd_and_hms(year, 6, 1, 0, 0, 0).single()?,
            Utc.with_ymd_and_hms(year, 9, 1, 0, 0, 0).single()?,
            Utc.with_ymd_and_hms(year, 12, 1, 0, 0, 0).single()?,
        ],
        SeasonTrackingType::Astronomical => astronomical_boundaries(year)?,
    };
    let northern = if now < boundaries[0] || now >= boundaries[3] {
        "winter"
    } else if now < boundaries[1] {
        "spring"
    } else if now < boundaries[2] {
        "summer"
    } else {
        "autumn"
    };
    if latitude > 0.0 {
        Some(northern)
    } else {
        Some(match northern {
            "winter" => "summer",
            "spring" => "autumn",
            "summer" => "winter",
            _ => "spring",
        })
    }
}

// Meeus mean seasonal points are within minutes for the supported modern range,
// which is sufficient for minute-granularity state polling and matches the
// observable four-state contract of the upstream integration.
fn astronomical_boundaries(year: i32) -> Option<[DateTime<Utc>; 4]> {
    let y = (year as f64 - 2000.0) / 1000.0;
    let jde = [
        2_451_623.809_84 + 365_242.374_04 * y + 0.051_69 * y.powi(2)
            - 0.004_11 * y.powi(3)
            - 0.000_57 * y.powi(4),
        2_451_716.567_67 + 365_241.626_03 * y + 0.003_25 * y.powi(2) + 0.008_88 * y.powi(3)
            - 0.000_30 * y.powi(4),
        2_451_810.217_15 + 365_242.017_67 * y - 0.115_75 * y.powi(2)
            + 0.003_37 * y.powi(3)
            + 0.000_78 * y.powi(4),
        2_451_900.059_52 + 365_242.740_49 * y - 0.062_23 * y.powi(2) - 0.008_23 * y.powi(3)
            + 0.000_32 * y.powi(4),
    ];
    let convert = |julian: f64| {
        let seconds = ((julian - 2_440_587.5) * 86_400.0).round() as i64;
        Utc.timestamp_opt(seconds, 0).single()
    };
    Some([
        convert(jde[0])?,
        convert(jde[1])?,
        convert(jde[2])?,
        convert(jde[3])?,
    ])
}

pub fn polling_delay(seconds: u64) -> Duration {
    Duration::from_secs(seconds.max(5))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meteorological_seasons_swap_between_hemispheres() {
        let july = Utc.with_ymd_and_hms(2026, 7, 1, 12, 0, 0).unwrap();
        assert_eq!(
            season(july, 51.5, SeasonTrackingType::Meteorological),
            Some("summer")
        );
        assert_eq!(
            season(july, -33.9, SeasonTrackingType::Meteorological),
            Some("winter")
        );
        assert_eq!(season(july, 0.0, SeasonTrackingType::Meteorological), None);
    }

    #[test]
    fn astronomical_seasons_change_at_real_boundaries() {
        let before = Utc.with_ymd_and_hms(2026, 3, 20, 0, 0, 0).unwrap();
        let after = Utc.with_ymd_and_hms(2026, 3, 21, 0, 0, 0).unwrap();
        assert_eq!(
            season(before, 51.5, SeasonTrackingType::Astronomical),
            Some("winter")
        );
        assert_eq!(
            season(after, 51.5, SeasonTrackingType::Astronomical),
            Some("spring")
        );
    }

    #[tokio::test]
    async fn samples_complete_local_contract() {
        let config = LocalSensorConfig {
            worldclocks: vec![crate::config::WorldClockConfig {
                id: "tokyo".into(),
                name: "Tokyo".into(),
                timezone: "Asia/Tokyo".into(),
                format: "%H:%M".into(),
            }],
            ..LocalSensorConfig::default()
        };
        let (devices, failures) = sample(&config, Some(51.5), Utc::now()).await;
        assert_eq!(failures, 0);
        assert_eq!(devices.len(), 6);
        assert!(devices.iter().any(|device| device.protocol == "worldclock"));
        assert!(devices.iter().any(|device| device.protocol == "version"));
    }
}
