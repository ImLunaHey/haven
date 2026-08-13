use anyhow::{Context, Result, bail};
use chrono::{DateTime, Duration, Utc};
use reqwest::Client;
use serde::Deserialize;

use crate::{config::EnergyTariffProviderConfig, domain::EnergyTariffRate};

use super::{EnergyTariff, provider_tariff};

#[derive(Deserialize)]
struct Response {
    results: Vec<Price>,
}

#[derive(Deserialize)]
struct Price {
    value_inc_vat: f64,
    valid_from: DateTime<Utc>,
    valid_to: Option<DateTime<Utc>>,
}

pub(super) async fn fetch(
    client: &Client,
    provider: &EnergyTariffProviderConfig,
) -> Result<EnergyTariff> {
    let now = Utc::now();
    let response = client
        .get(provider.base_url.trim())
        .query(&[
            ("period_from", (now - Duration::hours(24)).to_rfc3339()),
            ("period_to", (now + Duration::hours(72)).to_rfc3339()),
            ("page_size", "250".into()),
        ])
        .send()
        .await
        .context("could not reach Octopus Energy")?
        .error_for_status()
        .context("Octopus Energy rejected the request")?
        .json::<Response>()
        .await
        .context("Octopus Energy returned invalid price data")?;

    let rates = parse_rates(response.results)?;
    Ok(provider_tariff(provider, rates))
}

fn parse_rates(prices: Vec<Price>) -> Result<Vec<EnergyTariffRate>> {
    if prices.iter().any(|price| !price.value_inc_vat.is_finite()) {
        bail!("Octopus Energy returned a non-finite price");
    }
    Ok(prices
        .into_iter()
        .map(|price| EnergyTariffRate {
            starts_at: price.valid_from,
            ends_at: price
                .valid_to
                .unwrap_or(price.valid_from + Duration::minutes(30)),
            unit_rate_minor_per_kwh: price.value_inc_vat,
            estimated: false,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_published_prices_without_marking_them_as_estimates() {
        let start = DateTime::parse_from_rfc3339("2026-08-12T12:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let rates = parse_rates(vec![Price {
            value_inc_vat: 18.42,
            valid_from: start,
            valid_to: Some(start + Duration::minutes(30)),
        }])
        .expect("rates");

        assert_eq!(rates.len(), 1);
        assert_eq!(rates[0].unit_rate_minor_per_kwh, 18.42);
        assert_eq!(rates[0].ends_at - rates[0].starts_at, Duration::minutes(30));
        assert!(!rates[0].estimated);
    }

    #[test]
    fn rejects_non_finite_prices() {
        let start = Utc::now();
        assert!(
            parse_rates(vec![Price {
                value_inc_vat: f64::NAN,
                valid_from: start,
                valid_to: None,
            }])
            .is_err()
        );
    }
}
