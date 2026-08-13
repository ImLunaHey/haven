use anyhow::{Context, Result, bail};
use chrono::{DateTime, Duration, Utc};
use reqwest::Client;
use serde::Deserialize;

use crate::{config::EnergyTariffProviderConfig, domain::EnergyTariffRate};

use super::{EnergyTariff, provider_tariff};

const QUERY: &str = "{viewer{homes{currentSubscription{priceInfo{today{total startsAt}tomorrow{total startsAt}}}}}}";

#[derive(Deserialize)]
struct Response {
    data: Data,
}

#[derive(Deserialize)]
struct Data {
    viewer: Viewer,
}

#[derive(Deserialize)]
struct Viewer {
    homes: Vec<Home>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Home {
    current_subscription: Option<Subscription>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Subscription {
    price_info: PriceInfo,
}

#[derive(Deserialize)]
struct PriceInfo {
    today: Vec<Price>,
    tomorrow: Vec<Price>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Price {
    total: f64,
    starts_at: DateTime<Utc>,
}

pub(super) async fn fetch(
    client: &Client,
    provider: &EnergyTariffProviderConfig,
) -> Result<EnergyTariff> {
    let response = client
        .post(provider.base_url.trim_end_matches('/'))
        .bearer_auth(provider.token.trim())
        .json(&serde_json::json!({ "query": QUERY }))
        .send()
        .await
        .context("could not reach Tibber")?
        .error_for_status()
        .context("Tibber rejected the request")?
        .json::<Response>()
        .await
        .context("Tibber returned invalid price data")?;
    let home = response
        .data
        .viewer
        .homes
        .into_iter()
        .find_map(|home| home.current_subscription)
        .context("Tibber account has no active home subscription")?;
    let mut prices = home.price_info.today;
    prices.extend(home.price_info.tomorrow);
    if prices.iter().any(|price| !price.total.is_finite()) {
        bail!("Tibber returned a non-finite price");
    }
    let rates = prices
        .into_iter()
        .map(|price| EnergyTariffRate {
            starts_at: price.starts_at,
            ends_at: price.starts_at + Duration::hours(1),
            unit_rate_minor_per_kwh: price.total * 100.0,
            estimated: false,
        })
        .collect();
    Ok(provider_tariff(provider, rates))
}
