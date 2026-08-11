use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct LightColor {
    pub hue: f64,
    pub saturation: f64,
    pub brightness: f64,
    pub kelvin: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct LightMatrix {
    pub tiles: Vec<LightMatrixTile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct LightMatrixTile {
    pub index: u8,
    pub width: u8,
    pub height: u8,
    pub x: f64,
    pub y: f64,
    pub colors: Vec<LightColor>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum LightingEffectMode {
    Off,
    Move,
    Morph,
    Flame,
    SkySunrise,
    SkySunset,
    SkyClouds,
}

impl LightingEffectMode {
    pub(super) fn as_str(&self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Move => "move",
            Self::Morph => "morph",
            Self::Flame => "flame",
            Self::SkySunrise => "sky_sunrise",
            Self::SkySunset => "sky_sunset",
            Self::SkyClouds => "sky_clouds",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum LightingEffectDirection {
    Forward,
    Reverse,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct LightingEffect {
    pub mode: LightingEffectMode,
    pub speed_ms: u32,
    /// The requested run time when commanding an effect, and the time left when observed.
    /// Zero means that the effect should continue until explicitly stopped.
    pub remaining_seconds: u64,
    pub direction: Option<LightingEffectDirection>,
    pub palette: Vec<LightColor>,
}

pub(crate) fn valid_light_color(color: &LightColor) -> bool {
    color.hue.is_finite()
        && (0.0..=360.0).contains(&color.hue)
        && color.saturation.is_finite()
        && (0.0..=100.0).contains(&color.saturation)
        && color.brightness.is_finite()
        && (0.0..=100.0).contains(&color.brightness)
        && (1_500..=9_000).contains(&color.kelvin)
}

pub(crate) fn valid_lighting_effect(effect: &LightingEffect) -> bool {
    (100..=3_600_000).contains(&effect.speed_ms)
        && effect.remaining_seconds <= 31_536_000
        && effect.palette.len() <= 16
        && effect.palette.iter().all(valid_light_color)
        && match effect.mode {
            LightingEffectMode::Off => true,
            LightingEffectMode::Move => effect.direction.is_some() && effect.palette.is_empty(),
            LightingEffectMode::Morph => !effect.palette.is_empty(),
            LightingEffectMode::Flame => effect.palette.is_empty(),
            LightingEffectMode::SkySunrise
            | LightingEffectMode::SkySunset
            | LightingEffectMode::SkyClouds => effect.palette.len() >= 6,
        }
}

pub(crate) fn valid_light_matrix(matrix: &LightMatrix) -> bool {
    !matrix.tiles.is_empty()
        && matrix.tiles.len() <= 16
        && matrix.tiles.iter().enumerate().all(|(position, tile)| {
            tile.index as usize == position
                && (1..=8).contains(&tile.width)
                && (1..=8).contains(&tile.height)
                && tile.x.is_finite()
                && tile.y.is_finite()
                && tile.colors.len() == usize::from(tile.width) * usize::from(tile.height)
                && tile.colors.iter().all(valid_light_color)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn color() -> LightColor {
        LightColor {
            hue: 220.0,
            saturation: 70.0,
            brightness: 50.0,
            kelvin: 3_500,
        }
    }

    #[test]
    fn validates_bounded_hsbk_colours() {
        assert!(valid_light_color(&color()));
        assert!(!valid_light_color(&LightColor {
            hue: f64::NAN,
            ..color()
        }));
    }

    #[test]
    fn matrix_geometry_requires_every_pixel() {
        let mut matrix = LightMatrix {
            tiles: vec![LightMatrixTile {
                index: 0,
                width: 2,
                height: 2,
                x: 0.0,
                y: 0.0,
                colors: vec![color(); 4],
            }],
        };
        assert!(valid_light_matrix(&matrix));
        matrix.tiles[0].colors.pop();
        assert!(!valid_light_matrix(&matrix));
    }

    #[test]
    fn effects_require_mode_specific_fields() {
        let mut effect = LightingEffect {
            mode: LightingEffectMode::Move,
            speed_ms: 2_000,
            remaining_seconds: 0,
            direction: Some(LightingEffectDirection::Forward),
            palette: Vec::new(),
        };
        assert!(valid_lighting_effect(&effect));
        effect.direction = None;
        assert!(!valid_lighting_effect(&effect));
        effect.mode = LightingEffectMode::Morph;
        effect.palette.push(color());
        assert!(valid_lighting_effect(&effect));
    }
}
