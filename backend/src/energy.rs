use crate::domain::{Capability, CapabilityKind, Device};

mod accumulator;
mod daily;
mod estimate;
mod forecast;
mod forecast_profile;
pub(crate) mod meter_api;
pub(crate) mod meter_detail;
mod meter_history;
mod meter_quality;
mod overview;
pub(crate) mod providers;
mod sampling;
pub(crate) mod tariff;
mod topology;

pub(crate) use accumulator::PoeEnergyLoad;
pub(crate) use daily::totals as daily_totals;
pub(crate) use forecast::build as build_forecast;
pub(crate) use overview::build_energy_overview_with_poe;
pub(crate) use sampling::run as energy_sampler;

pub(crate) fn capability_number(
    device: &Device,
    kind: CapabilityKind,
) -> Option<(&Capability, f64)> {
    device
        .capabilities
        .iter()
        .find(|capability| capability.kind == kind)
        .and_then(|capability| capability.value.number().map(|value| (capability, value)))
}

pub(crate) fn power_in_watts(capability: &Capability, value: f64) -> f64 {
    match capability.unit.as_deref() {
        Some("kW") => value * 1_000.0,
        Some("mW") => value / 1_000.0,
        _ => value,
    }
}
