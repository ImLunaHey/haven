use anyhow::{Context, Result, bail};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Timelike, Utc};
use chrono_tz::Tz;
use reqwest::Client;
use serde::Deserialize;

use crate::{
    config::EnergyTariffProviderConfig,
    domain::{EnergyTariff, EnergyTariffRate},
};

use super::provider_tariff;

const FORECAST_DAYS: i64 = 30;

#[derive(Deserialize)]
struct Response {
    tariff_type: String,
    effective_from: NaiveDate,
    effective_to: Option<NaiveDate>,
    daily_supply_charge: Option<f64>,
    demand: Option<serde_json::Value>,
    rates: Vec<Rate>,
}

#[derive(Deserialize)]
struct Rate {
    rate: f64,
    start_time: String,
    end_time: String,
    days: String,
    season_months: Option<Vec<u32>>,
}

pub(super) async fn fetch(
    client: &Client,
    provider: &EnergyTariffProviderConfig,
    timezone: &str,
) -> Result<EnergyTariff> {
    let response = client
        .get(provider.base_url.trim())
        .send()
        .await
        .context("could not reach Open Energy")?
        .error_for_status()
        .context("Open Energy rejected the request")?
        .json::<Response>()
        .await
        .context("Open Energy returned invalid tariff data")?;
    let timezone = timezone
        .parse::<Tz>()
        .context("Open Energy requires a valid local forecast timezone")?;
    let mut tariff = parse_tariff(provider, response, timezone, Utc::now())?;
    tariff.status = Some(
        "Network charges only; Open Energy rates exclude GST, retailer charges, demand charges and export credits."
            .into(),
    );
    Ok(tariff)
}

fn parse_tariff(
    provider: &EnergyTariffProviderConfig,
    response: Response,
    timezone: Tz,
    now: DateTime<Utc>,
) -> Result<EnergyTariff> {
    if response.demand.is_some() || matches!(response.tariff_type.as_str(), "demand" | "tou_demand")
    {
        bail!("Open Energy demand tariffs are not supported by Haven's unit-rate cost model");
    }
    if response.rates.is_empty()
        || response.rates.iter().any(|rate| {
            !rate.rate.is_finite()
                || rate.rate < 0.0
                || parse_minute(&rate.start_time).is_none()
                || parse_minute(&rate.end_time).is_none()
                || !matches!(
                    rate.days.as_str(),
                    "all" | "weekday" | "weekdays" | "weekend" | "weekends"
                )
                || rate.season_months.as_ref().is_some_and(|months| {
                    months.is_empty() || months.iter().any(|month| !(1..=12).contains(month))
                })
        })
    {
        bail!("Open Energy returned an invalid import-rate schedule");
    }
    if response
        .daily_supply_charge
        .is_some_and(|charge| !charge.is_finite() || charge < 0.0)
    {
        bail!("Open Energy returned an invalid daily network charge");
    }

    let local_today = now.with_timezone(&timezone).date_naive();
    if local_today < response.effective_from
        || response
            .effective_to
            .is_some_and(|effective_to| local_today > effective_to)
    {
        bail!("the configured Open Energy tariff is not currently effective");
    }

    let start = DateTime::from_timestamp(now.timestamp().div_euclid(1_800) * 1_800, 0)
        .unwrap_or(now)
        - Duration::hours(24);
    let end = now + Duration::days(FORECAST_DAYS);
    let mut rates = Vec::new();
    let mut instant = start;
    while instant < end {
        let local = instant.with_timezone(&timezone);
        if response
            .effective_to
            .is_none_or(|effective_to| local.date_naive() <= effective_to)
        {
            let upstream = active_rate(&response.rates, local)
                .context("Open Energy tariff has a gap in its import-rate schedule")?;
            push_rate(&mut rates, instant, upstream.rate * 100.0);
        }
        instant += Duration::minutes(30);
    }

    let mut tariff = provider_tariff(provider, rates);
    tariff.currency = "AUD".into();
    tariff.unit_rate_minor_per_kwh = tariff
        .rates
        .iter()
        .find(|rate| rate.starts_at <= now && now < rate.ends_at)
        .map_or(0.0, |rate| rate.unit_rate_minor_per_kwh);
    tariff.standing_charge_minor_per_day = response.daily_supply_charge.unwrap_or_default() * 100.0;
    Ok(tariff)
}

fn active_rate(rates: &[Rate], local: DateTime<Tz>) -> Option<&Rate> {
    let weekday = local.weekday().number_from_monday();
    let month = local.month();
    let minute = local.hour() * 60 + local.minute();
    let mut catchall = None;
    for rate in rates {
        let day_matches = match rate.days.as_str() {
            "all" => true,
            "weekday" | "weekdays" => weekday <= 5,
            "weekend" | "weekends" => weekday >= 6,
            _ => false,
        };
        let season_matches = rate
            .season_months
            .as_ref()
            .is_none_or(|months| months.contains(&month));
        if !day_matches || !season_matches {
            continue;
        }
        let start = parse_minute(&rate.start_time)?;
        let end = parse_minute(&rate.end_time)?;
        if start == end {
            catchall = Some(rate);
        } else if (start < end && start <= minute && minute < end)
            || (start > end && (minute >= start || minute < end))
        {
            return Some(rate);
        }
    }
    catchall
}

fn parse_minute(value: &str) -> Option<u32> {
    let (hour, minute) = value.split_once(':')?;
    let hour = hour.parse::<u32>().ok()?;
    let minute = minute.parse::<u32>().ok()?;
    (hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

fn push_rate(rates: &mut Vec<EnergyTariffRate>, starts_at: DateTime<Utc>, value: f64) {
    if let Some(previous) = rates.last_mut()
        && previous.ends_at == starts_at
        && previous.unit_rate_minor_per_kwh == value
    {
        previous.ends_at += Duration::minutes(30);
        return;
    }
    rates.push(EnergyTariffRate {
        starts_at,
        ends_at: starts_at + Duration::minutes(30),
        unit_rate_minor_per_kwh: value,
        estimated: false,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::EnergyTariffProviderKind;

    fn provider() -> EnergyTariffProviderConfig {
        EnergyTariffProviderConfig {
            id: "ausgrid-residential".into(),
            name: "Ausgrid residential network tariff".into(),
            kind: EnergyTariffProviderKind::OpenEnergy,
            base_url: "https://api.openenergy.org.au/api/v1/tariffs/ausgrid/EA025".into(),
            currency: "AUD".into(),
            ..EnergyTariffProviderConfig::default()
        }
    }

    fn response(rates: Vec<Rate>) -> Response {
        Response {
            tariff_type: "tou".into(),
            effective_from: NaiveDate::from_ymd_opt(2026, 7, 1).expect("date"),
            effective_to: None,
            daily_supply_charge: Some(0.50855),
            demand: None,
            rates,
        }
    }

    #[test]
    fn translates_local_time_of_use_prices_to_aud_cents() {
        let now = DateTime::parse_from_rfc3339("2026-08-12T07:30:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let tariff = parse_tariff(
            &provider(),
            response(vec![
                Rate {
                    rate: 0.32516,
                    start_time: "15:00".into(),
                    end_time: "21:00".into(),
                    days: "weekdays".into(),
                    season_months: Some(vec![1, 2, 3, 6, 7, 8, 11, 12]),
                },
                Rate {
                    rate: 0.05357,
                    start_time: "00:00".into(),
                    end_time: "00:00".into(),
                    days: "all".into(),
                    season_months: None,
                },
            ]),
            chrono_tz::Australia::Sydney,
            now,
        )
        .expect("tariff");

        assert_eq!(tariff.currency, "AUD");
        assert!((tariff.standing_charge_minor_per_day - 50.855).abs() < 0.000_001);
        assert!((tariff.unit_rate_minor_per_kwh - 32.516).abs() < 0.000_001);
        assert!(
            tariff
                .rates
                .iter()
                .any(|rate| { (rate.unit_rate_minor_per_kwh - 5.357).abs() < 0.000_001 })
        );
    }

    #[test]
    fn rejects_demand_tariffs_instead_of_understating_cost() {
        let mut data = response(Vec::new());
        data.tariff_type = "tou_demand".into();
        data.demand = Some(serde_json::json!({ "rate": 7.434 }));

        assert!(
            parse_tariff(&provider(), data, chrono_tz::Australia::Sydney, Utc::now(),).is_err()
        );
    }

    #[test]
    fn handles_overnight_windows_and_weekends() {
        let rates = vec![
            Rate {
                rate: 0.10,
                start_time: "21:00".into(),
                end_time: "07:00".into(),
                days: "weekends".into(),
                season_months: None,
            },
            Rate {
                rate: 0.20,
                start_time: "00:00".into(),
                end_time: "00:00".into(),
                days: "all".into(),
                season_months: None,
            },
        ];
        let saturday = DateTime::parse_from_rfc3339("2026-08-15T22:00:00+10:00")
            .expect("timestamp")
            .with_timezone(&chrono_tz::Australia::Sydney);
        let monday = DateTime::parse_from_rfc3339("2026-08-17T22:00:00+10:00")
            .expect("timestamp")
            .with_timezone(&chrono_tz::Australia::Sydney);

        assert_eq!(
            active_rate(&rates, saturday).map(|rate| rate.rate),
            Some(0.10)
        );
        assert_eq!(
            active_rate(&rates, monday).map(|rate| rate.rate),
            Some(0.20)
        );
    }
}
