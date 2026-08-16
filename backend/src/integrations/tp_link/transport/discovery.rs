use std::{collections::HashMap, net::SocketAddr, time::Duration};

use rcgen::{KeyPair, PKCS_RSA_SHA256, RsaKeySize};
use serde_json::{Value, json};
use tokio::{net::UdpSocket, time::timeout};

use super::{LEGACY_PORT, TpLinkError, xor_decrypt, xor_encrypt};
use crate::integrations::tp_link::{TpLinkCandidate, legacy_candidate, smart_candidate};

const SMART_PORTS: [u16; 2] = [20_002, 20_004];
const DISCOVERY_HEADER_BYTES: usize = 16;
const INITIAL_CRC: u32 = 0x5A6B_7C8D;
const MAX_CANDIDATES: usize = 256;

pub async fn discover(search_seconds: u64) -> Result<Vec<TpLinkCandidate>, TpLinkError> {
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    socket.set_broadcast(true)?;
    let legacy = xor_encrypt(
        json!({"system":{"get_sysinfo":{}}}).to_string().as_bytes(),
        false,
    );
    let smart = smart_query()?;
    socket
        .send_to(
            &legacy,
            SocketAddr::from(([255, 255, 255, 255], LEGACY_PORT)),
        )
        .await?;
    for port in SMART_PORTS {
        socket
            .send_to(&smart, SocketAddr::from(([255, 255, 255, 255], port)))
            .await?;
    }

    let deadline = tokio::time::Instant::now() + Duration::from_secs(search_seconds);
    let mut candidates = HashMap::new();
    let mut buffer = vec![0_u8; 65_507];
    while candidates.len() < MAX_CANDIDATES {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        match timeout(remaining, socket.recv_from(&mut buffer)).await {
            Ok(Ok((length, source))) if allowed_source(source) => {
                if let Some(candidate) = candidate(&buffer[..length], source) {
                    let replace_legacy =
                        candidates
                            .get(&candidate.id)
                            .is_some_and(|known: &TpLinkCandidate| {
                                known.protocol == "legacy" && candidate.protocol != "legacy"
                            });
                    if replace_legacy || !candidates.contains_key(&candidate.id) {
                        candidates.insert(candidate.id.clone(), candidate);
                    }
                }
            }
            Ok(Ok(_)) => {}
            Ok(Err(error)) => return Err(error.into()),
            Err(_) => break,
        }
    }
    let mut candidates = candidates.into_values().collect::<Vec<_>>();
    candidates.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(candidates)
}

fn allowed_source(source: SocketAddr) -> bool {
    match source.ip() {
        std::net::IpAddr::V4(address) => {
            address.is_private() || address.is_link_local() || address.is_loopback()
        }
        std::net::IpAddr::V6(address) => address.is_unique_local() || address.is_loopback(),
    }
}

fn candidate(payload: &[u8], source: SocketAddr) -> Option<TpLinkCandidate> {
    let host = source.ip().to_string();
    match source.port() {
        LEGACY_PORT => {
            let value = serde_json::from_slice::<Value>(&xor_decrypt(payload)).ok()?;
            legacy_candidate(&host, &value)
        }
        port if SMART_PORTS.contains(&port) => {
            let value = smart_response(payload)?;
            smart_candidate(&host, &value)
        }
        _ => None,
    }
}

fn smart_response(payload: &[u8]) -> Option<Value> {
    let body = payload.get(DISCOVERY_HEADER_BYTES..)?;
    let declared = u16::from_be_bytes(payload.get(4..6)?.try_into().ok()?) as usize;
    (declared <= body.len())
        .then(|| serde_json::from_slice(&body[..declared]).ok())
        .flatten()
}

fn smart_query() -> Result<Vec<u8>, TpLinkError> {
    let key = KeyPair::generate_rsa_for(&PKCS_RSA_SHA256, RsaKeySize::_2048)
        .map_err(|error| TpLinkError::InvalidResponse(error.to_string()))?;
    let body = serde_json::to_vec(&json!({"params":{"rsa_key":key.public_key_pem()}}))
        .map_err(|error| TpLinkError::InvalidResponse(error.to_string()))?;
    let body_length = u16::try_from(body.len())
        .map_err(|_| TpLinkError::InvalidResponse("discovery query is too large".into()))?;
    let mut query = Vec::with_capacity(DISCOVERY_HEADER_BYTES + body.len());
    query.extend_from_slice(&[2, 0]);
    query.extend_from_slice(&1_u16.to_be_bytes());
    query.extend_from_slice(&body_length.to_be_bytes());
    query.extend_from_slice(&[17, 0]);
    query.extend_from_slice(&rand::random::<u32>().to_be_bytes());
    query.extend_from_slice(&INITIAL_CRC.to_be_bytes());
    query.extend_from_slice(&body);
    let crc = crc32fast::hash(&query);
    query[12..16].copy_from_slice(&crc.to_be_bytes());
    Ok(query)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smart_discovery_query_contains_a_bounded_rsa_key_and_valid_crc() {
        let query = smart_query().expect("query");
        assert_eq!(&query[..4], &[2, 0, 0, 1]);
        let body_length = u16::from_be_bytes(query[4..6].try_into().unwrap()) as usize;
        assert_eq!(query.len(), DISCOVERY_HEADER_BYTES + body_length);
        let body: Value = serde_json::from_slice(&query[DISCOVERY_HEADER_BYTES..]).unwrap();
        assert!(
            body["params"]["rsa_key"]
                .as_str()
                .unwrap()
                .starts_with("-----BEGIN PUBLIC KEY-----")
        );
        let actual = u32::from_be_bytes(query[12..16].try_into().unwrap());
        let mut check = query;
        check[12..16].copy_from_slice(&INITIAL_CRC.to_be_bytes());
        assert_eq!(actual, crc32fast::hash(&check));
    }

    #[test]
    fn smart_response_honours_the_declared_body_length() {
        let body = br#"{"result":{"error_code":0}}"#;
        let mut response = vec![0_u8; DISCOVERY_HEADER_BYTES];
        response[4..6].copy_from_slice(&(body.len() as u16).to_be_bytes());
        response.extend_from_slice(body);
        response.extend_from_slice(b"ignored");
        assert_eq!(
            smart_response(&response).unwrap()["result"]["error_code"],
            0
        );
    }
}
