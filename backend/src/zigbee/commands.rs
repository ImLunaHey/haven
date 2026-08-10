use apis_saltans_coordinator::{ColorControl, Coordinator, Level, OnOff};
use apis_saltans_hw::core;
use tokio::sync::oneshot;

use super::{Command, ZigbeeService, ZigbeeTarget};
use crate::domain::{CapabilityKind, CapabilityValue};

impl ZigbeeService {
    pub async fn command(
        &self,
        address: String,
        kind: CapabilityKind,
        value: CapabilityValue,
    ) -> Result<(), String> {
        let sender = self
            .commands
            .read()
            .await
            .clone()
            .ok_or_else(|| "the Zigbee coordinator is not ready".to_owned())?;
        let (response, result) = oneshot::channel();
        sender
            .send(Command::SetCapability {
                address,
                kind,
                value,
                response,
            })
            .await
            .map_err(|_| "the Zigbee coordinator stopped".to_owned())?;
        result
            .await
            .map_err(|_| "the Zigbee coordinator stopped".to_owned())?
    }
}

pub(super) async fn execute(
    coordinator: &Coordinator,
    target: &ZigbeeTarget,
    kind: CapabilityKind,
    value: CapabilityValue,
) -> Result<(), String> {
    let source = apis_saltans_hw::aps::apsde::IndividualEndpoint::new(core::Endpoint::new(1))
        .ok_or_else(|| "invalid coordinator endpoint".to_owned())?;
    match kind {
        CapabilityKind::Switch | CapabilityKind::Fan => {
            set_on_off(coordinator, target, source, &value).await
        }
        CapabilityKind::Brightness => set_brightness(coordinator, target, source, &value).await,
        CapabilityKind::ColorTemperature => {
            set_color_temperature(coordinator, target, source, &value).await
        }
        _ => Err(
            "this Zigbee capability is read-only or does not have a native command codec".into(),
        ),
    }
}

async fn set_on_off(
    coordinator: &Coordinator,
    target: &ZigbeeTarget,
    source: apis_saltans_hw::aps::apsde::IndividualEndpoint,
    value: &CapabilityValue,
) -> Result<(), String> {
    let endpoint = target
        .endpoints
        .get(&0x0006)
        .copied()
        .ok_or_else(|| "the device does not expose an On/Off cluster".to_owned())?;
    let destination = core::destination::Device::new(target.address.short_id(), endpoint).into();
    match value.boolean() {
        Some(true) => coordinator.on(destination, source).await,
        Some(false) => coordinator.off(destination, source).await,
        None => return Err("On/Off commands require a boolean value".into()),
    }
    .map_err(|error| error.to_string())
}

async fn set_brightness(
    coordinator: &Coordinator,
    target: &ZigbeeTarget,
    source: apis_saltans_hw::aps::apsde::IndividualEndpoint,
    value: &CapabilityValue,
) -> Result<(), String> {
    let endpoint = target
        .endpoints
        .get(&0x0008)
        .copied()
        .ok_or_else(|| "the device does not expose a Level cluster".to_owned())?;
    let destination = core::destination::Device::new(target.address.short_id(), endpoint).into();
    coordinator
        .move_to_level_with_on_off(
            destination,
            source,
            brightness_level(value)?,
            transition_duration()?,
            apis_saltans_zcl::Options::default(),
        )
        .await
        .map_err(|error| error.to_string())
}

async fn set_color_temperature(
    coordinator: &Coordinator,
    target: &ZigbeeTarget,
    source: apis_saltans_hw::aps::apsde::IndividualEndpoint,
    value: &CapabilityValue,
) -> Result<(), String> {
    let endpoint = target
        .endpoints
        .get(&0x0300)
        .copied()
        .ok_or_else(|| "the device does not expose a Color Control cluster".to_owned())?;
    let destination = core::destination::Device::new(target.address.short_id(), endpoint).into();
    coordinator
        .move_to_color_temperature(
            destination,
            source,
            color_temperature_mireds(value)?,
            transition_duration()?,
            apis_saltans_zcl::Options::default(),
        )
        .await
        .map_err(|error| error.to_string())
}

fn brightness_level(value: &CapabilityValue) -> Result<u8, String> {
    let percent = value
        .number()
        .filter(|value| (0.0..=100.0).contains(value))
        .ok_or_else(|| "brightness must be between 0 and 100 percent".to_owned())?;
    Ok((percent * 2.54).round() as u8)
}

fn color_temperature_mireds(value: &CapabilityValue) -> Result<core::units::Mireds, String> {
    let value = value
        .number()
        .filter(|value| (153.0..=500.0).contains(value))
        .ok_or_else(|| "color temperature must be between 153 and 500 mired".to_owned())?;
    core::units::Mireds::try_from(value.round() as u16)
        .map_err(|_| "invalid color temperature".to_owned())
}

fn transition_duration() -> Result<core::units::Deciseconds, String> {
    core::units::Deciseconds::try_from(3_u16).map_err(|_| "invalid transition duration".to_owned())
}

#[cfg(test)]
mod tests {
    use tokio::sync::{broadcast, mpsc};

    use super::*;
    use crate::config::ZigbeeConfig;

    #[test]
    fn converts_percent_brightness_to_zigbee_level() {
        assert_eq!(brightness_level(&CapabilityValue::Number(0.0)), Ok(0));
        assert_eq!(brightness_level(&CapabilityValue::Number(50.0)), Ok(127));
        assert_eq!(brightness_level(&CapabilityValue::Number(100.0)), Ok(254));
        assert!(brightness_level(&CapabilityValue::Number(101.0)).is_err());
    }

    #[test]
    fn validates_native_color_temperature_commands() {
        assert_eq!(
            color_temperature_mireds(&CapabilityValue::Number(250.0)).map(u16::from),
            Ok(250)
        );
        assert!(color_temperature_mireds(&CapabilityValue::Number(152.0)).is_err());
        assert!(color_temperature_mireds(&CapabilityValue::Boolean(true)).is_err());
    }

    #[tokio::test]
    async fn capability_commands_use_the_coordinator_boundary() {
        let (realtime, _) = broadcast::channel(4);
        let service = ZigbeeService::new(
            &ZigbeeConfig {
                enabled: true,
                ..ZigbeeConfig::default()
            },
            realtime,
        );
        let (commands, mut receiver) = mpsc::channel(1);
        service.set_commands(Some(commands)).await;
        tokio::spawn(async move {
            let Some(Command::SetCapability {
                address,
                kind,
                value,
                response,
            }) = receiver.recv().await
            else {
                return;
            };
            assert_eq!(address, "zigbee:00:11:22:33:44:55:66:77");
            assert_eq!(kind, CapabilityKind::Switch);
            assert_eq!(value, CapabilityValue::Boolean(true));
            let _ = response.send(Ok(()));
        });

        service
            .command(
                "zigbee:00:11:22:33:44:55:66:77".into(),
                CapabilityKind::Switch,
                CapabilityValue::Boolean(true),
            )
            .await
            .expect("command reaches coordinator boundary");
    }
}
