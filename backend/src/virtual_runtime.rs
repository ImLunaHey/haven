use crate::{
    AppState,
    domain::{CapabilityKind, CapabilityValue, Device, EnergyRole},
    energy::{capability_number, power_in_watts},
    state_engine::apply_event,
};
use uuid::Uuid;

pub(crate) async fn virtual_device_engine(state: AppState) {
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(4));
    let mut step = 0_f64;
    loop {
        tick.tick().await;
        step += 1.0;
        let targets = simulation_targets(&state, step).await;
        for (device_id, capability_id, value) in targets {
            let _ = apply_event(
                &state,
                device_id,
                capability_id,
                CapabilityValue::Number((value * 100.0).round() / 100.0),
                "virtual",
            )
            .await;
        }
        if step as i64 % 90 == 0 {
            simulate_doorbell_press(&state).await;
        }
    }
}

async fn simulation_targets(state: &AppState, step: f64) -> Vec<(Uuid, Uuid, f64)> {
    let home = state.home.read().await;
    let load_power_w = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter(|device| device.metadata.energy_role == Some(EnergyRole::Load))
        .map(|device| load_power_for_virtual_balance(device, step))
        .sum::<f64>();
    let solar_w = (((step / 34.0).sin() + 0.28).max(0.0) * 920.0).min(1_850.0);
    let battery_w = if solar_w > load_power_w + 160.0 {
        -(solar_w - load_power_w).min(430.0)
    } else {
        (load_power_w - solar_w).clamp(0.0, 320.0)
    };
    let grid_w = load_power_w - solar_w - battery_w;
    home.rooms
        .iter()
        .flat_map(|room| {
            room.devices
                .iter()
                .filter(|device| device_is_virtual(device))
                .flat_map(move |device| {
                    device.capabilities.iter().filter_map(move |capability| {
                        simulated_capability_value(
                            room.name.as_str(),
                            device,
                            &capability.kind,
                            capability.unit.as_deref(),
                            capability.value.number(),
                            step,
                            solar_w,
                            battery_w,
                            grid_w,
                        )
                        .map(|value| (device.id, capability.id, value))
                    })
                })
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn simulated_capability_value(
    room_name: &str,
    device: &Device,
    kind: &CapabilityKind,
    unit: Option<&str>,
    current: Option<f64>,
    step: f64,
    solar_w: f64,
    battery_w: f64,
    grid_w: f64,
) -> Option<f64> {
    match kind {
        CapabilityKind::Temperature => {
            let base = match room_name {
                "Outside" => 14.8,
                "Bathroom" => 23.1,
                _ => 22.0,
            };
            Some(base + (step / 18.0).sin() * 0.7)
        }
        CapabilityKind::Humidity => {
            let base = if room_name == "Bathroom" {
                55.0 + if (step as i64 % 90) > 65 { 22.0 } else { 0.0 }
            } else {
                47.0
            };
            Some(base + (step / 11.0).sin() * 2.0)
        }
        CapabilityKind::Power => {
            let watts = match device.metadata.energy_role {
                Some(EnergyRole::Solar) => solar_w,
                Some(EnergyRole::Battery) => battery_w,
                Some(EnergyRole::Grid) => grid_w,
                _ => virtual_load_power(device, step),
            };
            Some(if unit == Some("kW") {
                watts / 1_000.0
            } else {
                watts
            })
        }
        CapabilityKind::Energy => {
            let watts = match device.metadata.energy_role {
                Some(EnergyRole::Solar) => solar_w,
                Some(EnergyRole::Grid) => grid_w.max(0.0),
                _ => virtual_load_power(device, step),
            };
            Some(current.unwrap_or_default() + watts.max(0.0) * 4.0 / 3_600_000.0)
        }
        CapabilityKind::Battery => Some(68.0 + (step / 80.0).sin() * 8.0),
        CapabilityKind::EnergyStorage => Some((68.0 + (step / 80.0).sin() * 8.0) * 0.135),
        _ => None,
    }
}

async fn simulate_doorbell_press(state: &AppState) {
    let doorbell = {
        let home = state.home.read().await;
        home.rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.name == "Doorbell")
            .and_then(|device| {
                device
                    .capabilities
                    .iter()
                    .find(|capability| capability.kind == CapabilityKind::ButtonEvent)
                    .map(|capability| (device.id, capability.id))
            })
    };
    if let Some((device_id, capability_id)) = doorbell {
        let _ = apply_event(
            state,
            device_id,
            capability_id,
            CapabilityValue::Text("press".into()),
            "virtual",
        )
        .await;
    }
}

pub(crate) fn device_is_virtual(device: &Device) -> bool {
    device.metadata.integration.as_deref() == Some("virtual")
}

fn load_power_for_virtual_balance(device: &Device, step: f64) -> f64 {
    if device_is_virtual(device) {
        virtual_load_power(device, step)
    } else {
        capability_number(device, CapabilityKind::Power)
            .map(|(capability, value)| power_in_watts(capability, value))
            .unwrap_or_default()
    }
}

fn virtual_load_power(device: &Device, step: f64) -> f64 {
    match device.name.as_str() {
        "Refrigerator" => 94.0 + (step / 7.0).sin() * 18.0,
        "Network Rack" => 72.0 + (step / 13.0).sin() * 5.0,
        "Entertainment" => 38.0 + (step / 9.0).sin() * 4.0,
        _ => {
            let active = device.capabilities.iter().any(|capability| {
                matches!(
                    capability.kind,
                    CapabilityKind::Switch | CapabilityKind::Fan
                ) && capability.value.boolean() == Some(true)
            });
            if !active {
                return 0.3;
            }
            let brightness = capability_number(device, CapabilityKind::Brightness)
                .map(|(_, value)| value / 100.0)
                .unwrap_or(1.0);
            let maximum = if device.name.contains("Fan") {
                34.0
            } else if device.name.contains("Ceiling") {
                28.0
            } else if device.name.contains("Backlight") {
                12.0
            } else {
                18.0
            };
            1.2 + maximum * brightness.max(0.15)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed;

    #[test]
    fn physical_power_readings_are_preserved_for_virtual_balance() {
        let mut home = seed::seed().0;
        seed::ensure_energy_devices(&mut home);
        let device = home
            .rooms
            .iter_mut()
            .flat_map(|room| &mut room.devices)
            .find(|device| device.metadata.energy_role == Some(EnergyRole::Load))
            .expect("seeded load device");
        device.metadata.integration = Some("unifi".into());
        let power = device
            .capabilities
            .iter_mut()
            .find(|capability| capability.kind == CapabilityKind::Power)
            .expect("load power capability");
        power.value = CapabilityValue::Number(13.4);

        assert!(!device_is_virtual(device));
        assert_eq!(load_power_for_virtual_balance(device, 12.0), 13.4);
    }
}
