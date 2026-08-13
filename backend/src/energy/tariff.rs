use crate::domain::{EnergyTariffSettings, UpdateEnergyTariffInput};

pub(crate) fn validated(
    input: UpdateEnergyTariffInput,
) -> Result<EnergyTariffSettings, &'static str> {
    let provider = input
        .provider
        .map(|provider| provider.trim().to_owned())
        .filter(|provider| !provider.is_empty());
    if provider
        .as_ref()
        .is_some_and(|provider| provider.len() > 120)
    {
        return Err("Power provider must be 120 characters or fewer.");
    }
    if input
        .unit_rate_pence_per_kwh
        .is_some_and(|rate| !rate.is_finite() || !(0.0..=1_000.0).contains(&rate))
    {
        return Err("Power price must be between 0 and 1000 p/kWh.");
    }
    if input
        .standing_charge_pence_per_day
        .is_some_and(|rate| !rate.is_finite() || !(0.0..=10_000.0).contains(&rate))
    {
        return Err("Standing charge must be between 0 and 10000 p/day.");
    }
    if input
        .monthly_budget_pence
        .is_some_and(|budget| !budget.is_finite() || !(0.0..=10_000_000.0).contains(&budget))
    {
        return Err("Monthly budget must be between 0 and 100000 pounds.");
    }
    validate_schedule(&input.scheduled_rates)?;
    Ok(EnergyTariffSettings {
        provider,
        unit_rate_pence_per_kwh: input.unit_rate_pence_per_kwh,
        standing_charge_pence_per_day: input.standing_charge_pence_per_day,
        monthly_budget_pence: input.monthly_budget_pence,
        scheduled_rates: input.scheduled_rates,
    })
}

fn validate_schedule(
    periods: &[crate::domain::EnergyTariffSchedulePeriod],
) -> Result<(), &'static str> {
    let mut ids = std::collections::HashSet::new();
    for period in periods {
        if period.id.is_empty()
            || !ids.insert(period.id.as_str())
            || period.label.trim().is_empty()
            || period.label.len() > 80
            || period.start_minute >= 1_440
            || period.end_minute >= 1_440
            || period.start_minute == period.end_minute
            || period.weekdays.is_empty()
            || period.weekdays.iter().any(|day| *day > 6)
            || !period.unit_rate_minor_per_kwh.is_finite()
            || !(0.0..=1_000.0).contains(&period.unit_rate_minor_per_kwh)
        {
            return Err(
                "Scheduled rates need a label, valid times, weekdays and a price between 0 and 1000 p/kWh.",
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_optional_provider_and_accepts_a_manual_rate() {
        let settings = validated(UpdateEnergyTariffInput {
            provider: Some("  Octopus Energy  ".into()),
            unit_rate_pence_per_kwh: Some(24.51),
            standing_charge_pence_per_day: Some(55.0),
            monthly_budget_pence: Some(12_000.0),
            scheduled_rates: Vec::new(),
        })
        .expect("valid tariff");

        assert_eq!(settings.provider.as_deref(), Some("Octopus Energy"));
        assert_eq!(settings.unit_rate_pence_per_kwh, Some(24.51));
        assert_eq!(settings.monthly_budget_pence, Some(12_000.0));
    }

    #[test]
    fn rejects_non_finite_or_unreasonable_rates() {
        for rate in [f64::NAN, f64::INFINITY, -0.1, 1_000.1] {
            assert!(
                validated(UpdateEnergyTariffInput {
                    provider: None,
                    unit_rate_pence_per_kwh: Some(rate),
                    standing_charge_pence_per_day: None,
                    monthly_budget_pence: None,
                    scheduled_rates: Vec::new(),
                })
                .is_err()
            );
        }
    }

    #[test]
    fn validates_time_of_use_periods() {
        let period = crate::domain::EnergyTariffSchedulePeriod {
            id: "off_peak".into(),
            label: "Off peak".into(),
            start_minute: 30,
            end_minute: 330,
            weekdays: (0..=6).collect(),
            unit_rate_minor_per_kwh: 9.5,
        };
        assert!(validate_schedule(&[period]).is_ok());
    }
}
