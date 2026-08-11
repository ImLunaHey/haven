use super::codec::Packet;
use crate::{
    domain::{CapabilityKind, CapabilityValue, LightColor},
    integrations::ObservedCapability,
};
use anyhow::{Context, Result, ensure};

const COLOR_BYTES: usize = 8;

#[derive(Debug, Clone, PartialEq)]
struct ZonePage {
    total: usize,
    start: usize,
    colors: Vec<LightColor>,
}

pub(super) fn complete(packets: &[Packet]) -> bool {
    decode_pages(packets)
        .and_then(merge_pages)
        .is_ok_and(|colors| !colors.is_empty())
}

pub(super) fn decode(packets: &[Packet]) -> Result<Vec<LightColor>> {
    merge_pages(decode_pages(packets)?)
}

pub(super) fn observation(colors: Vec<LightColor>) -> ObservedCapability {
    ObservedCapability {
        name: Some("Light zones".into()),
        kind: CapabilityKind::LightZones,
        value: CapabilityValue::LightColors(colors),
        unit: None,
        writable: true,
        options: Vec::new(),
    }
}

pub(super) fn extended_payloads(colors: &[LightColor], transition_ms: u32) -> Result<Vec<Vec<u8>>> {
    ensure!(!colors.is_empty(), "at least one light zone is required");
    ensure!(colors.len() <= u16::MAX as usize, "too many light zones");
    let chunks = colors.chunks(82).collect::<Vec<_>>();
    chunks
        .iter()
        .enumerate()
        .map(|(chunk_index, colors)| {
            let start = chunk_index
                .checked_mul(82)
                .and_then(|value| u16::try_from(value).ok())
                .context("light zone index overflow")?;
            let mut payload = Vec::with_capacity(5 + 82 * COLOR_BYTES);
            payload.extend_from_slice(&transition_ms.to_le_bytes());
            payload.push(if chunk_index + 1 == chunks.len() {
                1
            } else {
                0
            });
            payload.extend_from_slice(&start.to_le_bytes());
            payload.push(u8::try_from(colors.len()).context("too many colors in zone packet")?);
            for color in *colors {
                encode_color(&mut payload, color);
            }
            payload.resize(8 + 82 * COLOR_BYTES, 0);
            Ok(payload)
        })
        .collect()
}

pub(super) fn legacy_payloads(colors: &[LightColor], transition_ms: u32) -> Result<Vec<Vec<u8>>> {
    ensure!(!colors.is_empty(), "at least one light zone is required");
    ensure!(
        colors.len() <= 256,
        "legacy LIFX strips support at most 256 zones"
    );
    colors
        .iter()
        .enumerate()
        .map(|(index, color)| {
            let index = u8::try_from(index).context("legacy light zone index overflow")?;
            let mut payload = vec![index, index];
            encode_color(&mut payload, color);
            payload.extend_from_slice(&transition_ms.to_le_bytes());
            payload.push(if usize::from(index) + 1 == colors.len() {
                1
            } else {
                0
            });
            Ok(payload)
        })
        .collect()
}

fn decode_pages(packets: &[Packet]) -> Result<Vec<ZonePage>> {
    ensure!(!packets.is_empty(), "LIFX returned no light zones");
    packets.iter().map(decode_page).collect()
}

fn decode_page(packet: &Packet) -> Result<ZonePage> {
    match packet.message_type {
        512 => decode_extended(&packet.payload),
        503 => decode_legacy(&packet.payload, 1),
        506 => decode_legacy(&packet.payload, 8),
        message_type => anyhow::bail!("unexpected LIFX zone packet type {message_type}"),
    }
}

fn decode_extended(payload: &[u8]) -> Result<ZonePage> {
    ensure!(payload.len() >= 5, "LIFX extended zone state was truncated");
    let total = usize::from(u16::from_le_bytes([payload[0], payload[1]]));
    let start = usize::from(u16::from_le_bytes([payload[2], payload[3]]));
    let count = usize::from(payload[4]);
    decode_color_page(payload, 5, total, start, count)
}

fn decode_legacy(payload: &[u8], packet_colors: usize) -> Result<ZonePage> {
    ensure!(payload.len() >= 2, "LIFX zone state was truncated");
    let total = usize::from(payload[0]);
    let start = usize::from(payload[1]);
    let count = packet_colors.min(total.saturating_sub(start));
    decode_color_page(payload, 2, total, start, count)
}

fn decode_color_page(
    payload: &[u8],
    offset: usize,
    total: usize,
    start: usize,
    count: usize,
) -> Result<ZonePage> {
    ensure!(total > 0, "LIFX light reported zero zones");
    ensure!(start < total, "LIFX light zone index was invalid");
    ensure!(count > 0, "LIFX light zone page was empty");
    ensure!(
        start.saturating_add(count) <= total,
        "LIFX light zone page exceeded the device size"
    );
    ensure!(
        payload.len() >= offset + count * COLOR_BYTES,
        "LIFX light zone colors were truncated"
    );
    let colors = (0..count)
        .map(|index| decode_color(payload, offset + index * COLOR_BYTES))
        .collect();
    Ok(ZonePage {
        total,
        start,
        colors,
    })
}

fn merge_pages(pages: Vec<ZonePage>) -> Result<Vec<LightColor>> {
    let total = pages.first().context("LIFX returned no light zones")?.total;
    ensure!(
        pages.iter().all(|page| page.total == total),
        "LIFX light zone pages disagreed about zone count"
    );
    let mut colors = vec![None; total];
    for page in pages {
        for (offset, color) in page.colors.into_iter().enumerate() {
            colors[page.start + offset] = Some(color);
        }
    }
    colors
        .into_iter()
        .enumerate()
        .map(|(index, color)| color.with_context(|| format!("LIFX light zone {index} was missing")))
        .collect()
}

fn decode_color(payload: &[u8], offset: usize) -> LightColor {
    LightColor {
        hue: scale(read_u16(payload, offset), 360.0),
        saturation: scale(read_u16(payload, offset + 2), 100.0),
        brightness: scale(read_u16(payload, offset + 4), 100.0),
        kelvin: read_u16(payload, offset + 6),
    }
}

fn encode_color(payload: &mut Vec<u8>, color: &LightColor) {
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

    fn color(hue: f64) -> LightColor {
        LightColor {
            hue,
            saturation: 80.0,
            brightness: 60.0,
            kelvin: 3_500,
        }
    }

    #[test]
    fn merges_out_of_order_extended_pages() {
        let colors = (0..90)
            .map(|index| color(f64::from(index)))
            .collect::<Vec<_>>();
        let payloads = extended_payloads(&colors, 250).expect("payloads");
        assert_eq!(payloads.len(), 2);
        let mut packets = payloads
            .into_iter()
            .map(|payload| {
                let count = usize::from(payload[7]);
                let mut state = 90_u16.to_le_bytes().to_vec();
                state.extend_from_slice(&payload[5..7]);
                state.push(payload[7]);
                state.extend_from_slice(&payload[8..8 + count * COLOR_BYTES]);
                Packet {
                    target: [0; 8],
                    message_type: 512,
                    payload: state,
                }
            })
            .collect::<Vec<_>>();
        packets.reverse();
        let decoded = decode(&packets).expect("zones");
        assert_eq!(decoded.len(), 90);
        assert!((decoded[89].hue - 89.0).abs() < 0.01);
    }

    #[test]
    fn legacy_writes_defer_apply_until_the_last_zone() {
        let payloads = legacy_payloads(&[color(20.0), color(40.0)], 300).expect("payloads");
        assert_eq!(payloads.len(), 2);
        assert_eq!(payloads[0].last(), Some(&0));
        assert_eq!(payloads[1].last(), Some(&1));
    }

    #[test]
    fn incomplete_pages_are_not_reported_as_complete() {
        let mut payload = 10_u16.to_le_bytes().to_vec();
        payload.extend_from_slice(&0_u16.to_le_bytes());
        payload.push(1);
        encode_color(&mut payload, &color(20.0));
        let packet = Packet {
            target: [0; 8],
            message_type: 512,
            payload,
        };
        assert!(!complete(&[packet]));
    }
}
