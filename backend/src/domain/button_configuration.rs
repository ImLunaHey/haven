use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{LightColor, lighting::valid_light_color};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[ts(export)]
pub struct ButtonConfiguration {
    pub haptic_duration_ms: u16,
    pub backlight_on_color: LightColor,
    pub backlight_off_color: LightColor,
}

pub(crate) fn valid_button_configuration(configuration: &ButtonConfiguration) -> bool {
    configuration.haptic_duration_ms <= 500
        && valid_light_color(&configuration.backlight_on_color)
        && valid_light_color(&configuration.backlight_off_color)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn configuration() -> ButtonConfiguration {
        ButtonConfiguration {
            haptic_duration_ms: 80,
            backlight_on_color: LightColor {
                hue: 220.0,
                saturation: 80.0,
                brightness: 70.0,
                kelvin: 3_500,
            },
            backlight_off_color: LightColor {
                hue: 220.0,
                saturation: 50.0,
                brightness: 10.0,
                kelvin: 3_500,
            },
        }
    }

    #[test]
    fn accepts_protocol_bounded_haptics_and_hsbk_colours() {
        assert!(valid_button_configuration(&configuration()));
        assert!(valid_button_configuration(&ButtonConfiguration {
            haptic_duration_ms: 500,
            ..configuration()
        }));
    }

    #[test]
    fn rejects_excessive_haptics_or_invalid_colours() {
        assert!(!valid_button_configuration(&ButtonConfiguration {
            haptic_duration_ms: 501,
            ..configuration()
        }));
        let mut invalid = configuration();
        invalid.backlight_off_color.brightness = 101.0;
        assert!(!valid_button_configuration(&invalid));
    }
}
