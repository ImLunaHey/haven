use std::collections::HashSet;

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;
use reqwest::Client;
use serde::Deserialize;

use crate::{
    config::EnergyTariffProviderConfig,
    domain::{EnergyTariff, EnergyTariffRate},
};

use super::provider_tariff;

#[derive(Deserialize)]
struct Response {
    #[serde(default, rename = "PVPC")]
    prices: Vec<Price>,
}

#[derive(Deserialize)]
struct Price {
    #[serde(rename = "Dia")]
    day: String,
    #[serde(rename = "Hora")]
    hour: String,
    #[serde(rename = "PCB")]
    mainland: String,
    #[serde(rename = "CYM")]
    ceuta_melilla: String,
}

#[derive(Clone, Copy)]
enum Area {
    Mainland,
    CeutaMelilla,
}

pub(super) async fn fetch(
    client: &Client,
    provider: &EnergyTariffProviderConfig,
    timezone: &str,
) -> Result<EnergyTariff> {
    let timezone = timezone
        .parse::<Tz>()
        .context("ESIOS PVPC requires a valid Spanish forecast timezone")?;
    let area = match provider.area.as_str() {
        "mainland" => Area::Mainland,
        "ceuta_melilla" => Area::CeutaMelilla,
        _ => bail!("ESIOS PVPC area must be mainland or ceuta_melilla"),
    };
    let today = Utc::now().with_timezone(&timezone).date_naive();
    let previous_day = today.pred_opt().context("PVPC date underflow")?;
    let next_day = today.succ_opt().context("PVPC date overflow")?;
    let (previous, current, next) = tokio::join!(
        fetch_day(client, provider, previous_day),
        fetch_day(client, provider, today),
        fetch_day(client, provider, next_day),
    );

    let current = parse_day(current?, area, today, timezone)?;
    if current.is_empty() {
        bail!("ESIOS has not published today's PVPC prices");
    }
    let mut rates = Vec::new();
    extend_optional(&mut rates, previous, area, previous_day, timezone);
    rates.extend(current);
    extend_optional(&mut rates, next, area, next_day, timezone);

    let mut tariff = provider_tariff(provider, rates);
    tariff.status = Some(
        "PVPC active-energy price only; contracted-power charges, meter rental and taxes are excluded."
            .into(),
    );
    Ok(tariff)
}

async fn fetch_day(
    client: &Client,
    provider: &EnergyTariffProviderConfig,
    day: NaiveDate,
) -> Result<Response> {
    let date = day.format("%Y-%m-%d").to_string();
    client
        .get(provider.base_url.trim())
        .query(&[("locale", "en"), ("date", date.as_str())])
        .send()
        .await
        .context("could not reach ESIOS")?
        .error_for_status()
        .context("ESIOS rejected the request")?
        .json::<Response>()
        .await
        .context("ESIOS returned invalid PVPC data")
}

fn extend_optional(
    rates: &mut Vec<EnergyTariffRate>,
    response: Result<Response>,
    area: Area,
    day: NaiveDate,
    timezone: Tz,
) {
    match response.and_then(|response| parse_day(response, area, day, timezone)) {
        Ok(day_rates) => rates.extend(day_rates),
        Err(error) => tracing::warn!(%day, %error, "optional ESIOS PVPC day unavailable"),
    }
}

fn parse_day(
    response: Response,
    area: Area,
    expected_day: NaiveDate,
    timezone: Tz,
) -> Result<Vec<EnergyTariffRate>> {
    if response.prices.is_empty() {
        return Ok(Vec::new());
    }
    let start = local_midnight(expected_day, timezone)?;
    let next_day = expected_day.succ_opt().context("PVPC date overflow")?;
    let end = local_midnight(next_day, timezone)?;
    let expected_hours = usize::try_from((end - start).num_hours()).unwrap_or_default();
    if response.prices.len() != expected_hours {
        bail!(
            "ESIOS returned {} PVPC rows for a {expected_hours}-hour day",
            response.prices.len()
        );
    }

    let mut labels = HashSet::new();
    response
        .prices
        .into_iter()
        .enumerate()
        .map(|(index, price)| {
            let day = NaiveDate::parse_from_str(&price.day, "%d/%m/%Y")
                .context("ESIOS returned an invalid PVPC date")?;
            if day != expected_day || !labels.insert(price.hour.clone()) || !valid_hour(&price.hour)
            {
                bail!("ESIOS returned an invalid PVPC hourly sequence");
            }
            let raw_value = match area {
                Area::Mainland => price.mainland,
                Area::CeutaMelilla => price.ceuta_melilla,
            };
            let euros_per_mwh = raw_value
                .replace(',', ".")
                .parse::<f64>()
                .context("ESIOS returned an invalid PVPC price")?;
            if !euros_per_mwh.is_finite() {
                bail!("ESIOS returned a non-finite PVPC price");
            }
            let starts_at = start + Duration::hours(index as i64);
            Ok(EnergyTariffRate {
                starts_at,
                ends_at: starts_at + Duration::hours(1),
                unit_rate_minor_per_kwh: euros_per_mwh / 10.0,
                estimated: false,
            })
        })
        .collect()
}

fn local_midnight(day: NaiveDate, timezone: Tz) -> Result<DateTime<Utc>> {
    timezone
        .with_ymd_and_hms(day.year(), day.month(), day.day(), 0, 0, 0)
        .single()
        .map(|value| value.with_timezone(&Utc))
        .context("ESIOS PVPC date has no unambiguous local midnight")
}

fn valid_hour(value: &str) -> bool {
    let Some((start, end)) = value.split_once('-') else {
        return false;
    };
    let (Ok(start), Ok(end)) = (start.parse::<u8>(), end.parse::<u8>()) else {
        return false;
    };
    start < 25 && end == start + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::EnergyTariffProviderKind;

    fn response(day: &str, hours: impl IntoIterator<Item = u8>) -> Response {
        Response {
            prices: hours
                .into_iter()
                .map(|hour| Price {
                    day: day.into(),
                    hour: format!("{hour:02}-{:02}", hour + 1),
                    mainland: if hour == 0 { "195,52" } else { "100,00" }.into(),
                    ceuta_melilla: if hour == 0 { "205,52" } else { "110,00" }.into(),
                })
                .collect(),
        }
    }

    #[test]
    fn converts_euros_per_mwh_and_selects_the_configured_area() {
        let day = NaiveDate::from_ymd_opt(2026, 8, 12).expect("date");
        let mainland = parse_day(
            response("12/08/2026", 0..24),
            Area::Mainland,
            day,
            chrono_tz::Europe::Madrid,
        )
        .expect("mainland prices");
        let ceuta = parse_day(
            response("12/08/2026", 0..24),
            Area::CeutaMelilla,
            day,
            chrono_tz::Africa::Ceuta,
        )
        .expect("Ceuta prices");

        assert_eq!(mainland.len(), 24);
        assert_eq!(mainland[0].unit_rate_minor_per_kwh, 19.552);
        assert_eq!(ceuta[0].unit_rate_minor_per_kwh, 20.552);
        assert_eq!(
            mainland[0].starts_at.to_rfc3339(),
            "2026-08-11T22:00:00+00:00"
        );
    }

    #[test]
    fn follows_23_and_25_hour_spanish_dst_days() {
        let spring_day = NaiveDate::from_ymd_opt(2025, 3, 30).expect("date");
        let spring_hours = [0, 1].into_iter().chain(3..24);
        let spring = parse_day(
            response("30/03/2025", spring_hours),
            Area::Mainland,
            spring_day,
            chrono_tz::Europe::Madrid,
        )
        .expect("spring prices");
        assert_eq!(spring.len(), 23);
        assert_eq!(
            spring.first().expect("first").starts_at.to_rfc3339(),
            "2025-03-29T23:00:00+00:00"
        );
        assert_eq!(
            spring.last().expect("last").ends_at.to_rfc3339(),
            "2025-03-30T22:00:00+00:00"
        );

        let autumn_day = NaiveDate::from_ymd_opt(2025, 10, 26).expect("date");
        let autumn = parse_day(
            response("26/10/2025", 0..25),
            Area::Mainland,
            autumn_day,
            chrono_tz::Europe::Madrid,
        )
        .expect("autumn prices");
        assert_eq!(autumn.len(), 25);
        assert_eq!(
            autumn.first().expect("first").starts_at.to_rfc3339(),
            "2025-10-25T22:00:00+00:00"
        );
        assert_eq!(
            autumn.last().expect("last").ends_at.to_rfc3339(),
            "2025-10-26T23:00:00+00:00"
        );
    }

    #[test]
    fn rejects_mismatched_dates_and_incomplete_days() {
        let day = NaiveDate::from_ymd_opt(2026, 8, 12).expect("date");
        assert!(
            parse_day(
                response("11/08/2026", 0..24),
                Area::Mainland,
                day,
                chrono_tz::Europe::Madrid
            )
            .is_err()
        );
        assert!(
            parse_day(
                response("12/08/2026", 0..23),
                Area::Mainland,
                day,
                chrono_tz::Europe::Madrid
            )
            .is_err()
        );
    }

    #[test]
    fn provider_configuration_uses_the_public_archive() {
        let provider = EnergyTariffProviderConfig {
            id: "spain-pvpc".into(),
            name: "Spain PVPC".into(),
            kind: EnergyTariffProviderKind::EsiosPvpc,
            base_url: "https://api.esios.ree.es/archives/70/download_json".into(),
            area: "mainland".into(),
            currency: "EUR".into(),
            ..EnergyTariffProviderConfig::default()
        };
        assert!(provider.token.is_empty());
    }
}
