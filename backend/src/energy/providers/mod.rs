mod esios_pvpc;
mod octopus;
mod open_energy;
mod tibber;

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Datelike, Duration, Timelike, Utc};
use chrono_tz::Tz;
use reqwest::Client;

use crate::{
    config::{EnergyTariffProviderConfig, EnergyTariffProviderKind as ConfigKind},
    domain::{
        EnergyTariff, EnergyTariffProvider, EnergyTariffProviderKind, EnergyTariffRate,
        EnergyTariffSettings,
    },
};

const CAP_RATE_MINOR_PER_KWH: f64 = 26.11;
const CAP_STANDING_MINOR_PER_DAY: f64 = 57.19;

pub(crate) fn catalogue(configured: &[EnergyTariffProviderConfig]) -> Vec<EnergyTariffProvider> {
    let mut providers = vec![
        EnergyTariffProvider {
            id: "price_cap".into(),
            name: "UK electricity price cap".into(),
            kind: EnergyTariffProviderKind::PriceCap,
            configured: true,
            provides_forecast: false,
            description: "Worst-case fallback when no tariff is configured".into(),
        },
        EnergyTariffProvider {
            id: "manual".into(),
            name: "Manual tariff".into(),
            kind: EnergyTariffProviderKind::Manual,
            configured: true,
            provides_forecast: false,
            description: "A fixed rate entered in Haven".into(),
        },
    ];
    providers.extend(configured.iter().map(|provider| {
        let description = match provider.kind {
            ConfigKind::Tibber => "Live today and tomorrow prices from Tibber",
            ConfigKind::Octopus => "Published half-hourly prices from Octopus Energy",
            ConfigKind::OpenEnergy => {
                "Published Australian electricity network prices from Open Energy"
            }
            ConfigKind::EsiosPvpc => {
                "Official hourly regulated electricity prices from Red Eléctrica"
            }
        };
        EnergyTariffProvider {
            id: provider.id.clone(),
            name: provider.name.clone(),
            kind: domain_kind(provider.kind),
            configured: true,
            provides_forecast: true,
            description: description.into(),
        }
    }));
    providers
}

pub(crate) async fn resolve(
    client: &Client,
    settings: &EnergyTariffSettings,
    configured: &[EnergyTariffProviderConfig],
    timezone: &str,
) -> EnergyTariff {
    let now = Utc::now();
    if !settings.scheduled_rates.is_empty() {
        return scheduled_tariff(settings, timezone, now);
    }
    if let Some(rate) = settings.unit_rate_pence_per_kwh {
        return fixed_tariff(
            settings.provider.as_deref().unwrap_or("manual"),
            settings.provider.as_deref().unwrap_or("Manual tariff"),
            EnergyTariffProviderKind::Manual,
            rate,
            settings.standing_charge_pence_per_day.unwrap_or_default(),
            false,
            None,
            now,
        );
    }
    let Some(provider_id) = settings.provider.as_deref() else {
        return cap_tariff(None, now);
    };
    let Some(provider) = configured
        .iter()
        .find(|provider| provider.id == provider_id)
    else {
        return cap_tariff(
            Some("The selected provider is not configured; using the price cap."),
            now,
        );
    };
    match fetch(client, provider, timezone).await {
        Ok(tariff) => tariff,
        Err(error) => {
            tracing::warn!(provider = %provider.id, %error, "tariff provider refresh failed");
            provider_fallback(provider, now)
        }
    }
}

fn scheduled_tariff(
    settings: &EnergyTariffSettings,
    timezone: &str,
    now: DateTime<Utc>,
) -> EnergyTariff {
    let timezone = timezone.parse::<Tz>().unwrap_or(chrono_tz::UTC);
    let fallback = settings
        .unit_rate_pence_per_kwh
        .unwrap_or(CAP_RATE_MINOR_PER_KWH);
    let fallback_estimated = settings.unit_rate_pence_per_kwh.is_none();
    let start =
        DateTime::from_timestamp(now.timestamp().div_euclid(1_800) * 1_800, 0).unwrap_or(now);
    let slots = (-48..=30 * 48)
        .map(|offset| {
            let starts_at = start + Duration::minutes(i64::from(offset * 30));
            let local = starts_at.with_timezone(&timezone);
            let minute = (local.hour() * 60 + local.minute()) as u16;
            let weekday = local.weekday().num_days_from_monday() as u8;
            let scheduled = settings.scheduled_rates.iter().find(|period| {
                period.weekdays.contains(&weekday)
                    && time_matches(period.start_minute, period.end_minute, minute)
            });
            EnergyTariffRate {
                starts_at,
                ends_at: starts_at + Duration::minutes(30),
                unit_rate_minor_per_kwh: scheduled
                    .map(|period| period.unit_rate_minor_per_kwh)
                    .unwrap_or(fallback),
                estimated: scheduled.is_none() && fallback_estimated,
            }
        })
        .collect::<Vec<_>>();
    let rates = merge_rates(slots);
    EnergyTariff {
        provider_id: "scheduled".into(),
        provider_name: settings
            .provider
            .clone()
            .unwrap_or_else(|| "Scheduled tariff".into()),
        kind: EnergyTariffProviderKind::Manual,
        currency: "GBP".into(),
        unit_rate_minor_per_kwh: rate_at(&rates, now).unwrap_or(fallback),
        standing_charge_minor_per_day: settings
            .standing_charge_pence_per_day
            .unwrap_or(CAP_STANDING_MINOR_PER_DAY),
        estimated: rates.iter().any(|rate| rate.estimated),
        status: fallback_estimated.then(|| {
            "Times outside your schedule use the price cap as a worst-case estimate.".into()
        }),
        rates,
        updated_at: now,
    }
}

fn time_matches(start: u16, end: u16, minute: u16) -> bool {
    if start < end {
        start <= minute && minute < end
    } else {
        minute >= start || minute < end
    }
}

fn merge_rates(rates: Vec<EnergyTariffRate>) -> Vec<EnergyTariffRate> {
    let mut merged: Vec<EnergyTariffRate> = Vec::new();
    for rate in rates {
        if let Some(previous) = merged.last_mut()
            && previous.ends_at == rate.starts_at
            && previous.unit_rate_minor_per_kwh == rate.unit_rate_minor_per_kwh
            && previous.estimated == rate.estimated
        {
            previous.ends_at = rate.ends_at;
        } else {
            merged.push(rate);
        }
    }
    merged
}

async fn fetch(
    client: &Client,
    provider: &EnergyTariffProviderConfig,
    timezone: &str,
) -> Result<EnergyTariff> {
    let request = match provider.kind {
        ConfigKind::Tibber => tibber::fetch(client, provider).await,
        ConfigKind::Octopus => octopus::fetch(client, provider).await,
        ConfigKind::OpenEnergy => open_energy::fetch(client, provider, timezone).await,
        ConfigKind::EsiosPvpc => esios_pvpc::fetch(client, provider, timezone).await,
    };
    let mut tariff = request.with_context(|| format!("{} tariff request failed", provider.name))?;
    if tariff.rates.is_empty() {
        bail!("provider returned no usable rates");
    }
    tariff.rates.sort_by_key(|rate| rate.starts_at);
    tariff.unit_rate_minor_per_kwh =
        rate_at(&tariff.rates, Utc::now()).unwrap_or(tariff.rates[0].unit_rate_minor_per_kwh);
    Ok(tariff)
}

fn provider_fallback(provider: &EnergyTariffProviderConfig, now: DateTime<Utc>) -> EnergyTariff {
    if provider.currency.eq_ignore_ascii_case("GBP") {
        return cap_tariff(
            Some("The live tariff is unavailable; using the price cap until it reconnects."),
            now,
        );
    }
    let mut tariff = fixed_tariff(
        &provider.id,
        &provider.name,
        domain_kind(provider.kind),
        0.0,
        0.0,
        true,
        Some(
            "The live tariff is unavailable, so cost estimates are paused until it reconnects."
                .into(),
        ),
        now,
    );
    tariff.currency = provider.currency.to_ascii_uppercase();
    tariff
}

pub(super) fn provider_tariff(
    provider: &EnergyTariffProviderConfig,
    rates: Vec<EnergyTariffRate>,
) -> EnergyTariff {
    EnergyTariff {
        provider_id: provider.id.clone(),
        provider_name: provider.name.clone(),
        kind: domain_kind(provider.kind),
        currency: provider.currency.to_ascii_uppercase(),
        unit_rate_minor_per_kwh: 0.0,
        standing_charge_minor_per_day: provider.standing_charge_minor_per_day,
        estimated: false,
        status: None,
        rates,
        updated_at: Utc::now(),
    }
}

fn cap_tariff(status: Option<&str>, now: DateTime<Utc>) -> EnergyTariff {
    fixed_tariff(
        "price_cap",
        "UK electricity price cap",
        EnergyTariffProviderKind::PriceCap,
        CAP_RATE_MINOR_PER_KWH,
        CAP_STANDING_MINOR_PER_DAY,
        true,
        status.map(str::to_owned),
        now,
    )
}

#[allow(clippy::too_many_arguments)]
fn fixed_tariff(
    id: &str,
    name: &str,
    kind: EnergyTariffProviderKind,
    rate: f64,
    standing_charge: f64,
    estimated: bool,
    status: Option<String>,
    now: DateTime<Utc>,
) -> EnergyTariff {
    let starts_at = DateTime::from_timestamp(now.timestamp() / 3_600 * 3_600, 0).unwrap_or(now);
    EnergyTariff {
        provider_id: id.into(),
        provider_name: name.into(),
        kind,
        currency: "GBP".into(),
        unit_rate_minor_per_kwh: rate,
        standing_charge_minor_per_day: standing_charge,
        estimated,
        status,
        rates: vec![EnergyTariffRate {
            starts_at: starts_at - Duration::hours(24),
            ends_at: starts_at + Duration::days(30),
            unit_rate_minor_per_kwh: rate,
            estimated,
        }],
        updated_at: now,
    }
}

fn rate_at(rates: &[EnergyTariffRate], instant: DateTime<Utc>) -> Option<f64> {
    rates
        .iter()
        .find(|rate| rate.starts_at <= instant && instant < rate.ends_at)
        .map(|rate| rate.unit_rate_minor_per_kwh)
}

const fn domain_kind(kind: ConfigKind) -> EnergyTariffProviderKind {
    match kind {
        ConfigKind::Tibber => EnergyTariffProviderKind::Tibber,
        ConfigKind::Octopus => EnergyTariffProviderKind::Octopus,
        ConfigKind::OpenEnergy => EnergyTariffProviderKind::OpenEnergy,
        ConfigKind::EsiosPvpc => EnergyTariffProviderKind::EsiosPvpc,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_rate_wins_and_cap_is_the_empty_fallback() {
        let manual = fixed_tariff(
            "manual",
            "Manual",
            EnergyTariffProviderKind::Manual,
            19.5,
            0.0,
            false,
            None,
            Utc::now(),
        );
        assert_eq!(manual.unit_rate_minor_per_kwh, 19.5);
        assert!(!manual.estimated);

        let cap = cap_tariff(None, Utc::now());
        assert_eq!(cap.unit_rate_minor_per_kwh, CAP_RATE_MINOR_PER_KWH);
        assert!(cap.estimated);
    }

    #[test]
    fn scheduled_rates_override_the_cap_only_during_configured_times() {
        let settings = EnergyTariffSettings {
            scheduled_rates: vec![crate::domain::EnergyTariffSchedulePeriod {
                id: "cheap".into(),
                label: "Cheap".into(),
                start_minute: 0,
                end_minute: 360,
                weekdays: (0..=6).collect(),
                unit_rate_minor_per_kwh: 8.0,
            }],
            ..EnergyTariffSettings::default()
        };
        let now = DateTime::parse_from_rfc3339("2026-08-12T02:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let tariff = scheduled_tariff(&settings, "UTC", now);
        assert_eq!(tariff.unit_rate_minor_per_kwh, 8.0);
        assert!(tariff.rates.iter().any(|rate| rate.estimated));
        assert!(tariff.rates.iter().any(|rate| !rate.estimated));
    }
}
