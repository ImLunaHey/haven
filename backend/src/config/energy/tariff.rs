use std::{collections::HashSet, path::Path};

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EnergyTariffProviderKind {
    #[default]
    Tibber,
    Octopus,
    OpenEnergy,
    EsiosPvpc,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct EnergyTariffProviderConfig {
    pub id: String,
    pub name: String,
    pub kind: EnergyTariffProviderKind,
    pub base_url: String,
    pub token: String,
    pub area: String,
    #[serde(default = "default_currency")]
    pub currency: String,
    pub standing_charge_minor_per_day: f64,
}

fn default_currency() -> String {
    "GBP".into()
}

pub(super) fn validate(
    providers: &[EnergyTariffProviderConfig],
    forecast_timezone: &str,
    path: &Path,
) -> Result<()> {
    let mut provider_ids = HashSet::new();
    for provider in providers {
        validate_common(provider, &mut provider_ids, path)?;
        match provider.kind {
            EnergyTariffProviderKind::Tibber => anyhow::ensure!(
                !provider.token.trim().is_empty(),
                "{}: Tibber tariff providers require token",
                path.display()
            ),
            EnergyTariffProviderKind::OpenEnergy => anyhow::ensure!(
                provider.currency.eq_ignore_ascii_case("AUD")
                    && forecast_timezone.starts_with("Australia/"),
                "{}: Open Energy tariff providers use AUD and require an Australian forecast timezone",
                path.display()
            ),
            EnergyTariffProviderKind::EsiosPvpc => anyhow::ensure!(
                provider.currency.eq_ignore_ascii_case("EUR")
                    && matches!(provider.area.as_str(), "mainland" | "ceuta_melilla")
                    && matches!(
                        forecast_timezone,
                        "Europe/Madrid" | "Atlantic/Canary" | "Africa/Ceuta"
                    ),
                "{}: ESIOS PVPC tariff providers use EUR and require area mainland or ceuta_melilla with a Spanish forecast timezone",
                path.display()
            ),
            EnergyTariffProviderKind::Octopus => {}
        }
    }
    Ok(())
}

fn validate_common(
    provider: &EnergyTariffProviderConfig,
    provider_ids: &mut HashSet<String>,
    path: &Path,
) -> Result<()> {
    anyhow::ensure!(
        super::safe_id(&provider.id)
            && provider_ids.insert(provider.id.to_ascii_lowercase())
            && !provider.name.trim().is_empty()
            && provider.name.len() <= 120
            && provider.currency.len() == 3
            && provider
                .currency
                .bytes()
                .all(|byte| byte.is_ascii_alphabetic())
            && provider.standing_charge_minor_per_day.is_finite()
            && (0.0..=10_000.0).contains(&provider.standing_charge_minor_per_day)
            && provider.base_url.parse::<reqwest::Url>().is_ok_and(|url| {
                matches!(url.scheme(), "http" | "https")
                    && url.username().is_empty()
                    && url.password().is_none()
            }),
        "{}: energy tariff providers require a unique safe ID, name and credential-free HTTP(S) URL",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provider(kind: EnergyTariffProviderKind) -> EnergyTariffProviderConfig {
        EnergyTariffProviderConfig {
            id: "provider".into(),
            name: "Provider".into(),
            kind,
            base_url: "https://example.com/prices".into(),
            currency: "GBP".into(),
            ..EnergyTariffProviderConfig::default()
        }
    }

    #[test]
    fn octopus_public_prices_do_not_require_a_token() {
        let mut octopus = provider(EnergyTariffProviderKind::Octopus);
        octopus.standing_charge_minor_per_day = 55.0;
        assert!(validate(&[octopus], "Europe/London", Path::new("test.toml")).is_ok());
    }

    #[test]
    fn open_energy_network_tariffs_require_aud_but_no_token() {
        let mut open_energy = provider(EnergyTariffProviderKind::OpenEnergy);
        open_energy.currency = "AUD".into();
        assert!(validate(&[open_energy], "Australia/Sydney", Path::new("test.toml")).is_ok());
    }

    #[test]
    fn esios_pvpc_requires_a_spanish_area_timezone_and_euros() {
        let mut pvpc = provider(EnergyTariffProviderKind::EsiosPvpc);
        pvpc.currency = "EUR".into();
        pvpc.area = "mainland".into();
        assert!(validate(&[pvpc.clone()], "Europe/Madrid", Path::new("test.toml")).is_ok());

        let wrong_area = EnergyTariffProviderConfig {
            area: "peninsula".into(),
            ..pvpc.clone()
        };
        assert!(validate(&[wrong_area], "Europe/Madrid", Path::new("test.toml")).is_err());
        assert!(validate(&[pvpc], "Europe/London", Path::new("test.toml")).is_err());
    }
}
