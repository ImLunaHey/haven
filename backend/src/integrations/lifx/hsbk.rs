use crate::domain::LightColor;

pub(super) const BYTES: usize = 8;

pub(super) fn decode(payload: &[u8], offset: usize) -> LightColor {
    LightColor {
        hue: scale(read_u16(payload, offset), 360.0),
        saturation: scale(read_u16(payload, offset + 2), 100.0),
        brightness: scale(read_u16(payload, offset + 4), 100.0),
        kelvin: read_u16(payload, offset + 6),
    }
}

pub(super) fn encode(payload: &mut Vec<u8>, color: &LightColor) {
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

    #[test]
    fn round_trips_all_four_little_endian_channels() {
        let color = LightColor {
            hue: 210.0,
            saturation: 72.0,
            brightness: 41.0,
            kelvin: 4_200,
        };
        let mut payload = vec![7];
        encode(&mut payload, &color);
        assert_eq!(payload.len(), 1 + BYTES);
        let decoded = decode(&payload, 1);
        assert!((decoded.hue - color.hue).abs() < 0.01);
        assert!((decoded.saturation - color.saturation).abs() < 0.01);
        assert!((decoded.brightness - color.brightness).abs() < 0.01);
        assert_eq!(decoded.kelvin, color.kelvin);
    }
}
