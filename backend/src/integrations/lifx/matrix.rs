use super::{client::LifxClient, codec::Packet};
use crate::{
    domain::{CapabilityKind, CapabilityValue, LightColor, LightMatrix, LightMatrixTile},
    integrations::ObservedCapability,
};
use anyhow::{Context, Result, ensure};
use std::collections::HashSet;

const TILE_BYTES: usize = 55;
const COLOR_BYTES: usize = 8;
const MAX_TILES: usize = 16;

#[derive(Debug, Clone, PartialEq)]
struct TileGeometry {
    index: u8,
    width: u8,
    height: u8,
    x: f64,
    y: f64,
}

impl LifxClient {
    pub(super) async fn light_matrix(&self) -> Result<LightMatrix> {
        let chain = self.request(701, &[], 702, false).await?;
        let geometries = decode_chain(&chain.payload)?;
        let width = geometries
            .first()
            .context("LIFX matrix chain was empty")?
            .width;
        let count = u8::try_from(geometries.len()).context("too many LIFX matrix tiles")?;
        let packets = self
            .request_many_until(707, &[0, count, 0, 0, 0, width], false, |packets| {
                matrix_pages_complete(packets, count)
            })
            .await?;
        decode_matrix(&geometries, &packets)
    }
}

pub(super) fn observation(matrix: LightMatrix) -> ObservedCapability {
    ObservedCapability {
        name: Some("Light matrix".into()),
        kind: CapabilityKind::LightMatrix,
        value: CapabilityValue::LightMatrix(matrix),
        unit: None,
        writable: true,
        options: Vec::new(),
    }
}

pub(super) fn payloads(matrix: &LightMatrix, transition_ms: u32) -> Result<Vec<Vec<u8>>> {
    ensure!(
        !matrix.tiles.is_empty(),
        "at least one matrix tile is required"
    );
    ensure!(matrix.tiles.len() <= MAX_TILES, "too many matrix tiles");
    matrix
        .tiles
        .iter()
        .enumerate()
        .map(|(position, tile)| {
            ensure!(
                usize::from(tile.index) == position,
                "matrix tile indices must be contiguous"
            );
            let expected = usize::from(tile.width) * usize::from(tile.height);
            ensure!(
                (1..=64).contains(&expected),
                "invalid matrix tile dimensions"
            );
            ensure!(
                tile.colors.len() == expected,
                "matrix tile colors did not match its dimensions"
            );
            let mut payload = vec![tile.index, 1, 0, 0, 0, tile.width];
            payload.extend_from_slice(&transition_ms.to_le_bytes());
            for color in &tile.colors {
                encode_color(&mut payload, color);
            }
            for _ in tile.colors.len()..64 {
                encode_color(
                    &mut payload,
                    &LightColor {
                        hue: 0.0,
                        saturation: 0.0,
                        brightness: 0.0,
                        kelvin: 3_500,
                    },
                );
            }
            Ok(payload)
        })
        .collect()
}

fn decode_chain(payload: &[u8]) -> Result<Vec<TileGeometry>> {
    ensure!(
        payload.len() > 1 + MAX_TILES * TILE_BYTES,
        "LIFX device chain was truncated"
    );
    let start = payload[0];
    let count = usize::from(payload[1 + MAX_TILES * TILE_BYTES]);
    ensure!(start == 0, "LIFX device chain did not start at zero");
    ensure!(
        (1..=MAX_TILES).contains(&count),
        "LIFX device chain count was invalid"
    );
    (0..count)
        .map(|index| {
            let offset = 1 + index * TILE_BYTES;
            let width = payload[offset + 16];
            let height = payload[offset + 17];
            ensure!(
                width > 0 && height > 0 && usize::from(width) * usize::from(height) <= 64,
                "LIFX matrix dimensions were invalid"
            );
            Ok(TileGeometry {
                index: u8::try_from(index)?,
                width,
                height,
                x: f64::from(f32::from_le_bytes(
                    payload[offset + 8..offset + 12].try_into()?,
                )),
                y: f64::from(f32::from_le_bytes(
                    payload[offset + 12..offset + 16].try_into()?,
                )),
            })
        })
        .collect()
}

fn matrix_pages_complete(packets: &[Packet], count: u8) -> bool {
    packets.len() >= usize::from(count)
        && packets.iter().all(|packet| packet.message_type == 711)
        && packets
            .iter()
            .filter_map(|packet| packet.payload.first())
            .copied()
            .collect::<HashSet<_>>()
            .len()
            >= usize::from(count)
}

fn decode_matrix(geometries: &[TileGeometry], packets: &[Packet]) -> Result<LightMatrix> {
    let mut tiles = Vec::with_capacity(geometries.len());
    for geometry in geometries {
        let packet = packets
            .iter()
            .find(|packet| {
                packet.message_type == 711 && packet.payload.first() == Some(&geometry.index)
            })
            .with_context(|| format!("LIFX matrix tile {} was missing", geometry.index))?;
        ensure!(
            packet.payload.len() >= 5 + 64 * COLOR_BYTES,
            "LIFX matrix colors were truncated"
        );
        ensure!(
            packet.payload[4] == geometry.width,
            "LIFX matrix width disagreed with its chain"
        );
        let color_count = usize::from(geometry.width) * usize::from(geometry.height);
        let colors = (0..color_count)
            .map(|index| decode_color(&packet.payload, 5 + index * COLOR_BYTES))
            .collect();
        tiles.push(LightMatrixTile {
            index: geometry.index,
            width: geometry.width,
            height: geometry.height,
            x: geometry.x,
            y: geometry.y,
            colors,
        });
    }
    Ok(LightMatrix { tiles })
}

pub(super) fn decode_color(payload: &[u8], offset: usize) -> LightColor {
    LightColor {
        hue: scale(read_u16(payload, offset), 360.0),
        saturation: scale(read_u16(payload, offset + 2), 100.0),
        brightness: scale(read_u16(payload, offset + 4), 100.0),
        kelvin: read_u16(payload, offset + 6),
    }
}

pub(super) fn encode_color(payload: &mut Vec<u8>, color: &LightColor) {
    payload.extend_from_slice(&scaled(color.hue, 360.0).to_le_bytes());
    payload.extend_from_slice(&scaled(color.saturation, 100.0).to_le_bytes());
    payload.extend_from_slice(&scaled(color.brightness, 100.0).to_le_bytes());
    payload.extend_from_slice(&color.kelvin.to_le_bytes());
}

fn read_u16(payload: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([payload[offset], payload[offset + 1]])
}
fn scale(value: u16, maximum: f64) -> f64 {
    f64::from(value) / f64::from(u16::MAX) * maximum
}
fn scaled(value: f64, maximum: f64) -> u16 {
    (value.clamp(0.0, maximum) / maximum * f64::from(u16::MAX)).round() as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{LifxConfig, LifxDeviceConfig};
    use tokio::net::UdpSocket;

    #[tokio::test]
    async fn reads_a_complete_out_of_order_matrix_chain_over_udp() {
        let server = UdpSocket::bind("127.0.0.1:0").await.expect("server");
        let endpoint = server.local_addr().expect("endpoint");
        let task = tokio::spawn(async move {
            let mut request = [0_u8; 1024];
            let (size, peer) = server.recv_from(&mut request).await.expect("chain request");
            let packet = super::super::codec::decode(&request[..size]).expect("packet");
            assert_eq!(packet.message_type, 701);
            let response =
                super::super::codec::encode(packet.target, 0, 702, &chain(2, 2, 2), false)
                    .expect("chain response");
            server.send_to(&response, peer).await.expect("send chain");

            let (size, peer) = server
                .recv_from(&mut request)
                .await
                .expect("matrix request");
            let packet = super::super::codec::decode(&request[..size]).expect("packet");
            assert_eq!(packet.message_type, 707);
            assert_eq!(&packet.payload[..6], &[0, 2, 0, 0, 0, 2]);
            for (index, hue) in [(1, 50.0), (0, 20.0)] {
                let state = state(index, 2, &vec![color(hue); 4]);
                let response =
                    super::super::codec::encode(packet.target, 0, 711, &state.payload, false)
                        .expect("state response");
                server.send_to(&response, peer).await.expect("send state");
            }
        });
        let device = LifxDeviceConfig {
            id: "tile".into(),
            name: "Tile".into(),
            host: endpoint.ip().to_string(),
            port: endpoint.port(),
            target: "d0:73:d5:12:34:56".into(),
            relay_count: None,
        };
        let matrix = LifxClient::new(&device, &LifxConfig::default())
            .expect("client")
            .light_matrix()
            .await
            .expect("matrix");
        assert_eq!(matrix.tiles.len(), 2);
        assert!((matrix.tiles[1].colors[0].hue - 50.0).abs() < 0.01);
        task.await.expect("server");
    }

    fn color(hue: f64) -> LightColor {
        LightColor {
            hue,
            saturation: 80.0,
            brightness: 60.0,
            kelvin: 3_500,
        }
    }
    fn chain(width: u8, height: u8, count: u8) -> Vec<u8> {
        let mut payload = vec![0; 1 + MAX_TILES * TILE_BYTES + 1];
        for index in 0..count {
            let offset = 1 + usize::from(index) * TILE_BYTES;
            payload[offset + 8..offset + 12].copy_from_slice(&f32::from(index).to_le_bytes());
            payload[offset + 16] = width;
            payload[offset + 17] = height;
        }
        payload[1 + MAX_TILES * TILE_BYTES] = count;
        payload
    }
    fn state(index: u8, width: u8, colors: &[LightColor]) -> Packet {
        let mut payload = vec![index, 0, 0, 0, width];
        for color in colors {
            encode_color(&mut payload, color);
        }
        while payload.len() < 5 + 64 * COLOR_BYTES {
            payload.push(0);
        }
        Packet {
            target: [0; 8],
            message_type: 711,
            payload,
        }
    }

    #[test]
    fn decodes_chain_geometry_and_out_of_order_tiles() {
        let geometries = decode_chain(&chain(2, 2, 2)).expect("chain");
        let packets = vec![
            state(1, 2, &vec![color(50.0); 4]),
            state(0, 2, &vec![color(20.0); 4]),
        ];
        let matrix = decode_matrix(&geometries, &packets).expect("matrix");
        assert_eq!(matrix.tiles.len(), 2);
        assert_eq!(matrix.tiles[1].x, 1.0);
        assert!((matrix.tiles[0].colors[0].hue - 20.0).abs() < 0.01);
    }

    #[test]
    fn set64_payloads_pad_each_tile_without_losing_geometry() {
        let matrix = LightMatrix {
            tiles: vec![LightMatrixTile {
                index: 0,
                width: 2,
                height: 2,
                x: 0.0,
                y: 0.0,
                colors: vec![color(30.0); 4],
            }],
        };
        let payload = payloads(&matrix, 250).expect("payloads").remove(0);
        assert_eq!(payload.len(), 522);
        assert_eq!(&payload[..6], &[0, 1, 0, 0, 0, 2]);
        assert_eq!(
            u32::from_le_bytes(payload[6..10].try_into().expect("duration")),
            250
        );
    }

    #[test]
    fn rejects_truncated_or_impossible_chains() {
        assert!(decode_chain(&[0]).is_err());
        assert!(decode_chain(&chain(0, 8, 1)).is_err());
    }
}
