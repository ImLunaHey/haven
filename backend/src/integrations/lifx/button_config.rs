use super::{client::LifxClient, hsbk};
use crate::{
    domain::{ButtonConfiguration, CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Result, ensure};

const GET_BUTTON_CONFIG: u16 = 909;
const SET_BUTTON_CONFIG: u16 = 910;
const STATE_BUTTON_CONFIG: u16 = 911;
const STATE_BYTES: usize = 2 + 2 * hsbk::BYTES;

impl LifxClient {
    pub(super) async fn button_configuration(&self) -> Result<ButtonConfiguration> {
        let packet = self
            .request(GET_BUTTON_CONFIG, &[], STATE_BUTTON_CONFIG, false)
            .await?;
        decode(&packet.payload)
    }
}

pub(super) fn observation(configuration: ButtonConfiguration) -> ObservedCapability {
    ObservedCapability {
        name: Some("Button feedback".into()),
        kind: CapabilityKind::ButtonConfiguration,
        value: CapabilityValue::ButtonConfiguration(configuration),
        unit: None,
        writable: true,
        options: Vec::new(),
    }
}

pub(super) fn command(value: &CapabilityValue) -> Result<Vec<u8>> {
    let CapabilityValue::ButtonConfiguration(configuration) = value else {
        anyhow::bail!("button configuration must be typed configuration data")
    };
    encode(configuration)
}

pub(super) fn set_message_type() -> u16 {
    SET_BUTTON_CONFIG
}

pub(super) fn state_message_type() -> u16 {
    STATE_BUTTON_CONFIG
}

fn decode(payload: &[u8]) -> Result<ButtonConfiguration> {
    ensure!(
        payload.len() >= STATE_BYTES,
        "LIFX button configuration was truncated"
    );
    let configuration = ButtonConfiguration {
        haptic_duration_ms: u16::from_le_bytes(payload[0..2].try_into()?),
        backlight_on_color: hsbk::decode(payload, 2),
        backlight_off_color: hsbk::decode(payload, 2 + hsbk::BYTES),
    };
    ensure!(
        crate::domain::valid_button_configuration(&configuration),
        "LIFX button configuration was outside protocol bounds"
    );
    Ok(configuration)
}

fn encode(configuration: &ButtonConfiguration) -> Result<Vec<u8>> {
    ensure!(
        crate::domain::valid_button_configuration(configuration),
        "LIFX button configuration was outside protocol bounds"
    );
    let mut payload = configuration.haptic_duration_ms.to_le_bytes().to_vec();
    hsbk::encode(&mut payload, &configuration.backlight_on_color);
    hsbk::encode(&mut payload, &configuration.backlight_off_color);
    debug_assert_eq!(payload.len(), STATE_BYTES);
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{LifxConfig, LifxDeviceConfig};
    use tokio::net::UdpSocket;

    fn configuration() -> ButtonConfiguration {
        ButtonConfiguration {
            haptic_duration_ms: 120,
            backlight_on_color: crate::domain::LightColor {
                hue: 240.0,
                saturation: 80.0,
                brightness: 65.0,
                kelvin: 3_500,
            },
            backlight_off_color: crate::domain::LightColor {
                hue: 240.0,
                saturation: 45.0,
                brightness: 8.0,
                kelvin: 3_500,
            },
        }
    }

    #[test]
    fn encodes_and_decodes_the_exact_eighteen_byte_wire_shape() {
        let value = configuration();
        let payload = encode(&value).expect("payload");
        assert_eq!(payload.len(), 18);
        assert_eq!(&payload[..2], &120_u16.to_le_bytes());
        let decoded = decode(&payload).expect("configuration");
        assert_eq!(decoded.haptic_duration_ms, 120);
        assert!((decoded.backlight_on_color.hue - 240.0).abs() < 0.01);
        assert!((decoded.backlight_off_color.brightness - 8.0).abs() < 0.01);
    }

    #[test]
    fn rejects_truncated_or_out_of_range_configuration() {
        assert!(decode(&[0; STATE_BYTES - 1]).is_err());
        let mut invalid = encode(&configuration()).expect("payload");
        invalid[..2].copy_from_slice(&501_u16.to_le_bytes());
        assert!(decode(&invalid).is_err());
    }

    #[tokio::test]
    async fn queries_and_sets_configuration_over_real_udp_packets() {
        let server = UdpSocket::bind("127.0.0.1:0").await.expect("server");
        let endpoint = server.local_addr().expect("endpoint");
        let state = encode(&configuration()).expect("state");
        let expected_set = state.clone();
        let task = tokio::spawn(async move {
            let mut bytes = [0_u8; 1024];
            let (size, peer) = server.recv_from(&mut bytes).await.expect("get request");
            let request = super::super::codec::decode(&bytes[..size]).expect("packet");
            assert_eq!(request.message_type, GET_BUTTON_CONFIG);
            let response =
                super::super::codec::encode(request.target, 0, STATE_BUTTON_CONFIG, &state, false)
                    .expect("response");
            server.send_to(&response, peer).await.expect("send state");

            let (size, peer) = server.recv_from(&mut bytes).await.expect("set request");
            let request = super::super::codec::decode(&bytes[..size]).expect("packet");
            assert_eq!(request.message_type, SET_BUTTON_CONFIG);
            assert_eq!(request.payload, expected_set);
            let response = super::super::codec::encode(
                request.target,
                1,
                STATE_BUTTON_CONFIG,
                &request.payload,
                false,
            )
            .expect("response");
            server.send_to(&response, peer).await.expect("send state");
        });
        let device = LifxDeviceConfig {
            id: "switch".into(),
            name: "Switch".into(),
            host: endpoint.ip().to_string(),
            port: endpoint.port(),
            target: "d0:73:d5:12:34:56".into(),
            relay_count: Some(4),
        };
        let client = LifxClient::new(&device, &LifxConfig::default()).expect("client");
        let observed = client.button_configuration().await.expect("configuration");
        assert_eq!(observed.haptic_duration_ms, 120);
        client
            .send_command(super::super::commands::Command::ButtonConfiguration(
                encode(&observed).expect("command"),
            ))
            .await
            .expect("set configuration");
        task.await.expect("server");
    }
}
