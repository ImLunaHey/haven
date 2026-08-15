use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aes::{
    Aes128,
    cipher::{Block, BlockDecrypt, BlockEncrypt, KeyInit},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use md5::{Digest, Md5};
use rand::RngExt;
use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS, Transport};
use serde_json::{Value, json};

use crate::config::RoborockConfig;

use super::{DeviceSnapshot, RoborockError};

const SALT: &[u8] = b"TXdfu$jyZ#TZHsg4";
const MAX_PACKET_BYTES: usize = 1_048_576;

pub struct MqttClient {
    host: String,
    port: u16,
    tls: bool,
    username: String,
    password: String,
    topic_user: String,
    security_endpoint: String,
    timeout: Duration,
}

impl MqttClient {
    pub fn new(config: &RoborockConfig) -> Result<Self, RoborockError> {
        let url = reqwest::Url::parse(&config.mqtt_url)
            .map_err(|_| RoborockError::InvalidResponse("invalid MQTT service URL".into()))?;
        let tls = match url.scheme() {
            "ssl" | "mqtts" => true,
            "tcp" | "mqtt" => false,
            _ => {
                return Err(RoborockError::InvalidResponse(
                    "unsupported MQTT service scheme".into(),
                ));
            }
        };
        if !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || !matches!(url.path(), "" | "/")
        {
            return Err(RoborockError::InvalidResponse(
                "invalid MQTT service URL".into(),
            ));
        }
        let host = url
            .host_str()
            .filter(|host| !host.is_empty())
            .ok_or_else(|| RoborockError::InvalidResponse("missing MQTT service host".into()))?;
        let port = url.port().unwrap_or(if tls { 8883 } else { 1883 });
        let user_hash = md5_hex(format!("{}:{}", config.rriot_u, config.rriot_k));
        let password_hash = md5_hex(format!("{}:{}", config.rriot_s, config.rriot_k));
        let key_hash = Md5::digest(config.rriot_k.as_bytes());
        Ok(Self {
            host: host.to_owned(),
            port,
            tls,
            username: user_hash[2..10].to_owned(),
            password: password_hash[16..].to_owned(),
            topic_user: config.rriot_u.clone(),
            security_endpoint: STANDARD.encode(&key_hash[8..14]),
            timeout: Duration::from_secs(config.timeout_seconds),
        })
    }

    pub async fn request(
        &self,
        device: &DeviceSnapshot,
        method: &str,
    ) -> Result<Value, RoborockError> {
        if device.protocol.as_deref() != Some("1.0") || device.local_key.is_empty() {
            return Err(RoborockError::UnsupportedDeviceProtocol);
        }
        if method.is_empty() || method.len() > 128 || !method.is_ascii() {
            return Err(RoborockError::InvalidResponse(
                "invalid device method".into(),
            ));
        }
        let request_id = rand::rng().random_range(10_000_u32..=32_767);
        let packet = encode_request(
            &device.local_key,
            method,
            request_id,
            &self.security_endpoint,
        )?;
        let incoming_topic = format!("rr/m/o/{}/{}/{}", self.topic_user, self.username, device.id);
        let outgoing_topic = format!("rr/m/i/{}/{}/{}", self.topic_user, self.username, device.id);
        let mut options = MqttOptions::new(
            format!("haven-roborock-{}", uuid::Uuid::new_v4()),
            &self.host,
            self.port,
        );
        options
            .set_keep_alive(Duration::from_secs(20))
            .set_clean_session(true)
            .set_credentials(&self.username, &self.password);
        if self.tls {
            options.set_transport(Transport::tls_with_default_config());
        }
        let (client, mut eventloop) = AsyncClient::new(options, 16);
        client
            .subscribe(&incoming_topic, QoS::AtLeastOnce)
            .await
            .map_err(|error| RoborockError::Mqtt(error.to_string()))?;

        let request = async {
            let mut published = false;
            loop {
                let event = eventloop
                    .poll()
                    .await
                    .map_err(|error| RoborockError::Mqtt(error.to_string()))?;
                match event {
                    Event::Incoming(Incoming::SubAck(_)) if !published => {
                        client
                            .publish(&outgoing_topic, QoS::AtLeastOnce, false, packet.clone())
                            .await
                            .map_err(|error| RoborockError::Mqtt(error.to_string()))?;
                        published = true;
                    }
                    Event::Incoming(Incoming::Publish(message))
                        if published && message.topic == incoming_topic =>
                    {
                        if let Some(response) =
                            decode_response(&message.payload, &device.local_key, request_id)?
                        {
                            return Ok(response);
                        }
                    }
                    _ => {}
                }
            }
        };
        tokio::time::timeout(self.timeout, request)
            .await
            .map_err(|_| RoborockError::Mqtt("device request timed out".into()))?
    }
}

fn encode_request(
    local_key: &str,
    method: &str,
    request_id: u32,
    security_endpoint: &str,
) -> Result<Vec<u8>, RoborockError> {
    let timestamp = unix_timestamp()?;
    let inner = json!({
        "id": request_id,
        "method": method,
        "params": [],
        "security": {
            "endpoint": security_endpoint,
            "nonce": hex::encode(rand::random::<[u8; 16]>()),
        },
    });
    let payload = json!({
        "dps": {"101": serde_json::to_string(&inner).map_err(protocol_error)?},
        "t": timestamp,
    });
    let payload = serde_json::to_vec(&payload).map_err(protocol_error)?;
    let encrypted = encrypt(&payload, &packet_key(local_key, timestamp))?;
    if encrypted.len() > u16::MAX as usize {
        return Err(RoborockError::InvalidResponse(
            "device request payload is too large".into(),
        ));
    }
    let mut packet = Vec::with_capacity(23 + encrypted.len());
    packet.extend_from_slice(b"1.0");
    packet.extend_from_slice(
        &rand::rng()
            .random_range(100_000_u32..=999_999)
            .to_be_bytes(),
    );
    packet.extend_from_slice(&rand::rng().random_range(10_000_u32..=99_999).to_be_bytes());
    packet.extend_from_slice(&timestamp.to_be_bytes());
    packet.extend_from_slice(&101_u16.to_be_bytes());
    packet.extend_from_slice(&(encrypted.len() as u16).to_be_bytes());
    packet.extend_from_slice(&encrypted);
    packet.extend_from_slice(&crc32fast::hash(&packet).to_be_bytes());
    Ok(packet)
}

fn decode_response(
    input: &[u8],
    local_key: &str,
    request_id: u32,
) -> Result<Option<Value>, RoborockError> {
    if input.len() > MAX_PACKET_BYTES {
        return Err(RoborockError::InvalidResponse(
            "device payload is too large".into(),
        ));
    }
    let Some(start) = input.windows(3).position(|window| window == b"1.0") else {
        return Ok(None);
    };
    let input = &input[start..];
    if input.len() < 23 {
        return Err(RoborockError::InvalidResponse(
            "truncated device payload".into(),
        ));
    }
    let timestamp = u32::from_be_bytes(input[11..15].try_into().expect("fixed timestamp"));
    let payload_len = u16::from_be_bytes(input[17..19].try_into().expect("fixed length")) as usize;
    let payload_end = 19_usize
        .checked_add(payload_len)
        .ok_or_else(|| RoborockError::InvalidResponse("invalid device payload length".into()))?;
    if payload_end + 4 > input.len() || payload_len == 0 || !payload_len.is_multiple_of(16) {
        return Err(RoborockError::InvalidResponse(
            "invalid device payload length".into(),
        ));
    }
    let expected = u32::from_be_bytes(
        input[payload_end..payload_end + 4]
            .try_into()
            .expect("fixed checksum"),
    );
    if crc32fast::hash(&input[..payload_end]) != expected {
        return Err(RoborockError::InvalidResponse(
            "device payload checksum failed".into(),
        ));
    }
    let plaintext = decrypt(&input[19..payload_end], &packet_key(local_key, timestamp))?;
    let envelope: Value = serde_json::from_slice(&plaintext).map_err(protocol_error)?;
    let Some(inner) = envelope.pointer("/dps/102").and_then(Value::as_str) else {
        return Ok(None);
    };
    let response: Value = serde_json::from_str(inner).map_err(protocol_error)?;
    if response.get("id").and_then(Value::as_u64) != Some(request_id as u64) {
        return Ok(None);
    }
    if let Some(error) = response.get("error") {
        return Err(RoborockError::Mqtt(format!(
            "device rejected request: {error}"
        )));
    }
    Ok(Some(response.get("result").cloned().unwrap_or(Value::Null)))
}

fn packet_key(local_key: &str, timestamp: u32) -> [u8; 16] {
    let hex = format!("{timestamp:08x}");
    let bytes = hex.as_bytes();
    let mut input = Vec::with_capacity(8 + local_key.len() + SALT.len());
    for index in [5, 6, 3, 7, 1, 2, 0, 4] {
        input.push(bytes[index]);
    }
    input.extend_from_slice(local_key.as_bytes());
    input.extend_from_slice(SALT);
    Md5::digest(input).into()
}

fn encrypt(plaintext: &[u8], key: &[u8; 16]) -> Result<Vec<u8>, RoborockError> {
    let pad = 16 - plaintext.len() % 16;
    let mut output = Vec::with_capacity(plaintext.len() + pad);
    output.extend_from_slice(plaintext);
    output.resize(plaintext.len() + pad, pad as u8);
    let cipher = Aes128::new_from_slice(key)
        .map_err(|_| RoborockError::InvalidResponse("invalid device key".into()))?;
    for chunk in output.chunks_exact_mut(16) {
        cipher.encrypt_block(Block::<Aes128>::from_mut_slice(chunk));
    }
    Ok(output)
}

fn decrypt(ciphertext: &[u8], key: &[u8; 16]) -> Result<Vec<u8>, RoborockError> {
    if ciphertext.is_empty() || !ciphertext.len().is_multiple_of(16) {
        return Err(RoborockError::InvalidResponse(
            "invalid encrypted device payload".into(),
        ));
    }
    let mut output = ciphertext.to_vec();
    let cipher = Aes128::new_from_slice(key)
        .map_err(|_| RoborockError::InvalidResponse("invalid device key".into()))?;
    for chunk in output.chunks_exact_mut(16) {
        cipher.decrypt_block(Block::<Aes128>::from_mut_slice(chunk));
    }
    let pad = *output
        .last()
        .ok_or_else(|| RoborockError::InvalidResponse("invalid device padding".into()))?
        as usize;
    if !(1..=16).contains(&pad)
        || output.len() < pad
        || !output[output.len() - pad..]
            .iter()
            .all(|byte| *byte as usize == pad)
    {
        return Err(RoborockError::InvalidResponse(
            "invalid device padding".into(),
        ));
    }
    output.truncate(output.len() - pad);
    Ok(output)
}

fn md5_hex(value: String) -> String {
    hex::encode(Md5::digest(value.as_bytes()))
}

fn unix_timestamp() -> Result<u32, RoborockError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| RoborockError::InvalidResponse("invalid clock".into()))?
        .as_secs()
        .try_into()
        .map_err(|_| RoborockError::InvalidResponse("invalid clock".into()))
}

fn protocol_error(error: impl std::fmt::Display) -> RoborockError {
    RoborockError::InvalidResponse(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_official_broker_credentials_and_topics() {
        let config = RoborockConfig {
            mqtt_url: "ssl://mqtt.example:8883".into(),
            rriot_u: "user".into(),
            rriot_s: "secret".into(),
            rriot_k: "key".into(),
            timeout_seconds: 10,
            ..RoborockConfig::default()
        };
        let client = MqttClient::new(&config).unwrap();
        assert_eq!(client.host, "mqtt.example");
        assert_eq!(client.port, 8883);
        assert!(client.tls);
        assert_eq!(client.username, md5_hex("user:key".into())[2..10]);
        assert_eq!(client.password, md5_hex("secret:key".into())[16..]);
    }

    #[test]
    fn request_packet_round_trips_through_response_decoder() {
        let local_key = "0123456789abcdef";
        let request = encode_request(local_key, "get_status", 12_345, "endpoint").unwrap();
        assert_eq!(&request[..3], b"1.0");

        let timestamp = unix_timestamp().unwrap();
        let inner =
            serde_json::to_string(&json!({"id": 12345, "result": [{"battery": 77}]})).unwrap();
        let plaintext =
            serde_json::to_vec(&json!({"dps": {"102": inner}, "t": timestamp})).unwrap();
        let encrypted = encrypt(&plaintext, &packet_key(local_key, timestamp)).unwrap();
        let mut response = Vec::new();
        response.extend_from_slice(b"1.0");
        response.extend_from_slice(&1_u32.to_be_bytes());
        response.extend_from_slice(&2_u32.to_be_bytes());
        response.extend_from_slice(&timestamp.to_be_bytes());
        response.extend_from_slice(&102_u16.to_be_bytes());
        response.extend_from_slice(&(encrypted.len() as u16).to_be_bytes());
        response.extend_from_slice(&encrypted);
        response.extend_from_slice(&crc32fast::hash(&response).to_be_bytes());

        let value = decode_response(&response, local_key, 12_345)
            .unwrap()
            .unwrap();
        assert_eq!(value[0]["battery"], 77);
    }

    #[test]
    fn rejects_modified_response_packets() {
        let mut packet =
            encode_request("0123456789abcdef", "get_status", 12_345, "endpoint").unwrap();
        packet[20] ^= 1;
        assert!(decode_response(&packet, "0123456789abcdef", 12_345).is_err());
    }
}
