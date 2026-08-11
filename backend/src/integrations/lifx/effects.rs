use super::{client::LifxClient, device::DeviceProfile, matrix};
use crate::{
    domain::{
        CapabilityKind, CapabilityValue, LightColor, LightingEffect, LightingEffectDirection,
        LightingEffectMode,
    },
    integrations::ObservedCapability,
};
use anyhow::{Context, Result, ensure};
use uuid::Uuid;

const NANOSECONDS_PER_SECOND: u64 = 1_000_000_000;
const MULTIZONE_STATE_BYTES: usize = 59;
const TILE_STATE_BYTES: usize = 187;
const TILE_PALETTE_OFFSET: usize = 59;
const MAX_PALETTE_COLORS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Family {
    MultiZone,
    Tile { sky: bool },
}

impl Family {
    pub(super) fn from_profile(profile: &DeviceProfile) -> Option<Self> {
        if profile.features.multizone {
            return Some(Self::MultiZone);
        }
        profile.features.matrix.then(|| Self::Tile {
            sky: profile.product_name.contains("Ceiling")
                && profile.firmware.is_some_and(|version| version >= (4, 4)),
        })
    }

    pub(super) fn tile(profile: &DeviceProfile) -> Option<Self> {
        profile.features.matrix.then(|| Self::Tile {
            sky: profile.product_name.contains("Ceiling")
                && profile.firmware.is_some_and(|version| version >= (4, 4)),
        })
    }
}

impl LifxClient {
    pub(super) async fn firmware_effect(&self, family: Family) -> Result<LightingEffect> {
        let (request, payload, response) = match family {
            Family::MultiZone => (507, Vec::new(), 509),
            Family::Tile { .. } => (718, vec![0, 0], 720),
        };
        let payload = &self
            .request(request, &payload, response, false)
            .await?
            .payload;
        match family {
            Family::MultiZone => decode_multizone(payload),
            Family::Tile { .. } => decode_tile(payload),
        }
    }
}

pub(super) fn observation(effect: LightingEffect, family: Family) -> ObservedCapability {
    let options = match family {
        Family::MultiZone => vec!["off", "move"],
        Family::Tile { sky: false } => vec!["off", "morph", "flame"],
        Family::Tile { sky: true } => vec![
            "off",
            "morph",
            "flame",
            "sky_sunrise",
            "sky_sunset",
            "sky_clouds",
        ],
    };
    ObservedCapability {
        name: Some("Firmware effect".into()),
        kind: CapabilityKind::LightingEffect,
        value: CapabilityValue::LightingEffect(effect),
        unit: None,
        writable: true,
        options: options.into_iter().map(str::to_owned).collect(),
    }
}

pub(super) fn command(family: Family, effect: &LightingEffect) -> Result<(u16, Vec<u8>)> {
    ensure!(
        crate::domain::valid_lighting_effect(effect),
        "invalid lighting effect"
    );
    match family {
        Family::MultiZone => Ok((508, encode_multizone(effect)?)),
        Family::Tile { sky } => Ok((719, encode_tile(effect, sky)?)),
    }
}

fn decode_multizone(payload: &[u8]) -> Result<LightingEffect> {
    ensure!(
        payload.len() >= MULTIZONE_STATE_BYTES,
        "LIFX multizone effect state was truncated"
    );
    let mode = match payload[4] {
        0 => LightingEffectMode::Off,
        1 => LightingEffectMode::Move,
        value => anyhow::bail!("unsupported LIFX multizone effect type {value}"),
    };
    let direction = (mode == LightingEffectMode::Move)
        .then(|| match read_u32(payload, 31) {
            0 => Ok(LightingEffectDirection::Reverse),
            1 => Ok(LightingEffectDirection::Forward),
            value => anyhow::bail!("unsupported LIFX effect direction {value}"),
        })
        .transpose()?;
    Ok(LightingEffect {
        mode,
        speed_ms: read_u32(payload, 7),
        remaining_seconds: nanos_to_seconds(read_u64(payload, 11)),
        direction,
        palette: Vec::new(),
    })
}

fn encode_multizone(effect: &LightingEffect) -> Result<Vec<u8>> {
    ensure!(
        matches!(
            effect.mode,
            LightingEffectMode::Off | LightingEffectMode::Move
        ),
        "effect is unavailable on LIFX multizone lights"
    );
    let mut payload = instance_id().to_le_bytes().to_vec();
    payload.push(u8::from(effect.mode == LightingEffectMode::Move));
    payload.extend_from_slice(&[0; 2]);
    payload.extend_from_slice(&effect.speed_ms.to_le_bytes());
    payload.extend_from_slice(&duration_nanos(effect.remaining_seconds).to_le_bytes());
    payload.extend_from_slice(&[0; 8]);
    payload.extend_from_slice(&[0; 4]);
    let direction = match effect.direction {
        Some(LightingEffectDirection::Reverse) => 0_u32,
        Some(LightingEffectDirection::Forward) => 1_u32,
        None if effect.mode == LightingEffectMode::Off => 1_u32,
        None => anyhow::bail!("move effect requires a direction"),
    };
    payload.extend_from_slice(&direction.to_le_bytes());
    payload.extend_from_slice(&[0; 24]);
    debug_assert_eq!(payload.len(), MULTIZONE_STATE_BYTES);
    Ok(payload)
}

fn decode_tile(payload: &[u8]) -> Result<LightingEffect> {
    ensure!(
        payload.len() >= TILE_STATE_BYTES,
        "LIFX tile effect state was truncated"
    );
    let mode = match (payload[5], payload[26]) {
        (0, _) => LightingEffectMode::Off,
        (2, _) => LightingEffectMode::Morph,
        (3, _) => LightingEffectMode::Flame,
        (5, 0) => LightingEffectMode::SkySunrise,
        (5, 1) => LightingEffectMode::SkySunset,
        (5, 2) => LightingEffectMode::SkyClouds,
        (5, value) => anyhow::bail!("unsupported LIFX sky effect type {value}"),
        (value, _) => anyhow::bail!("unsupported LIFX tile effect type {value}"),
    };
    let palette_count = usize::from(payload[TILE_PALETTE_OFFSET - 1]);
    ensure!(
        palette_count <= MAX_PALETTE_COLORS,
        "LIFX tile effect palette was invalid"
    );
    let palette = (0..palette_count)
        .map(|index| matrix::decode_color(payload, TILE_PALETTE_OFFSET + index * 8))
        .collect();
    Ok(LightingEffect {
        mode,
        speed_ms: read_u32(payload, 6),
        remaining_seconds: nanos_to_seconds(read_u64(payload, 10)),
        direction: None,
        palette,
    })
}

fn encode_tile(effect: &LightingEffect, supports_sky: bool) -> Result<Vec<u8>> {
    let (effect_type, sky_type) = match effect.mode {
        LightingEffectMode::Off => (0, 0),
        LightingEffectMode::Morph => (2, 0),
        LightingEffectMode::Flame => (3, 0),
        LightingEffectMode::SkySunrise if supports_sky => (5, 0),
        LightingEffectMode::SkySunset if supports_sky => (5, 1),
        LightingEffectMode::SkyClouds if supports_sky => (5, 2),
        LightingEffectMode::SkySunrise
        | LightingEffectMode::SkySunset
        | LightingEffectMode::SkyClouds => {
            anyhow::bail!("sky effects require a LIFX Ceiling running firmware 4.4 or newer")
        }
        LightingEffectMode::Move => anyhow::bail!("move effect requires a multizone light"),
    };
    ensure!(
        effect.palette.len() <= MAX_PALETTE_COLORS,
        "effect palette is too large"
    );
    let mut payload = vec![0, 0];
    payload.extend_from_slice(&instance_id().to_le_bytes());
    payload.push(effect_type);
    payload.extend_from_slice(&effect.speed_ms.to_le_bytes());
    payload.extend_from_slice(&duration_nanos(effect.remaining_seconds).to_le_bytes());
    payload.extend_from_slice(&[0; 8]);
    payload.push(sky_type);
    payload.extend_from_slice(&[0; 3]);
    payload.push(50);
    payload.extend_from_slice(&[0; 27]);
    payload.push(u8::try_from(effect.palette.len()).context("effect palette is too large")?);
    for color in &effect.palette {
        matrix::encode_color(&mut payload, color);
    }
    for _ in effect.palette.len()..MAX_PALETTE_COLORS {
        matrix::encode_color(&mut payload, &black());
    }
    debug_assert_eq!(payload.len(), TILE_STATE_BYTES + 1);
    Ok(payload)
}

fn black() -> LightColor {
    LightColor {
        hue: 0.0,
        saturation: 0.0,
        brightness: 0.0,
        kelvin: 3_500,
    }
}

fn duration_nanos(seconds: u64) -> u64 {
    if seconds == 0 {
        u64::MAX
    } else {
        seconds.saturating_mul(NANOSECONDS_PER_SECOND)
    }
}

fn nanos_to_seconds(nanos: u64) -> u64 {
    if nanos == u64::MAX {
        0
    } else {
        nanos.div_ceil(NANOSECONDS_PER_SECOND)
    }
}

fn instance_id() -> u32 {
    u32::from_le_bytes(
        Uuid::new_v4().as_bytes()[..4]
            .try_into()
            .expect("UUID prefix"),
    )
}

fn read_u32(payload: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(
        payload[offset..offset + 4]
            .try_into()
            .expect("bounded slice"),
    )
}

fn read_u64(payload: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(
        payload[offset..offset + 8]
            .try_into()
            .expect("bounded slice"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effect(mode: LightingEffectMode) -> LightingEffect {
        LightingEffect {
            mode,
            speed_ms: 4_000,
            remaining_seconds: 120,
            direction: None,
            palette: Vec::new(),
        }
    }

    #[test]
    fn multizone_move_round_trips_direction_speed_and_duration() {
        let mut value = effect(LightingEffectMode::Move);
        value.direction = Some(LightingEffectDirection::Reverse);
        let payload = encode_multizone(&value).expect("payload");
        let decoded = decode_multizone(&payload).expect("effect");
        assert_eq!(decoded.mode, LightingEffectMode::Move);
        assert_eq!(decoded.direction, Some(LightingEffectDirection::Reverse));
        assert_eq!(decoded.speed_ms, 4_000);
        assert_eq!(decoded.remaining_seconds, 120);
    }

    #[test]
    fn tile_morph_round_trips_a_bounded_palette() {
        let mut value = effect(LightingEffectMode::Morph);
        value.palette = vec![LightColor {
            hue: 210.0,
            saturation: 80.0,
            brightness: 60.0,
            kelvin: 3_500,
        }];
        let payload = encode_tile(&value, false).expect("payload");
        assert_eq!(payload.len(), 188);
        let decoded = decode_tile(&payload[1..]).expect("effect");
        assert_eq!(decoded.mode, LightingEffectMode::Morph);
        assert_eq!(decoded.palette.len(), 1);
        assert!((decoded.palette[0].hue - 210.0).abs() < 0.01);
    }

    #[test]
    fn sky_is_gated_by_product_firmware_and_truncated_states_fail() {
        let mut value = effect(LightingEffectMode::SkyClouds);
        value.palette = vec![black(); 6];
        assert!(encode_tile(&value, false).is_err());
        assert!(encode_tile(&value, true).is_ok());
        assert!(decode_multizone(&[0; MULTIZONE_STATE_BYTES - 1]).is_err());
        assert!(decode_tile(&[0; TILE_STATE_BYTES - 1]).is_err());
    }

    #[test]
    fn zero_duration_maps_to_the_protocols_continuous_sentinel() {
        assert_eq!(duration_nanos(0), u64::MAX);
        assert_eq!(nanos_to_seconds(u64::MAX), 0);
    }
}
