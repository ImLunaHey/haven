use crate::domain::CapabilityValue;

pub fn convert(
    value: &CapabilityValue,
    from: Option<&str>,
    to: Option<&str>,
) -> Option<CapabilityValue> {
    let (Some(from), Some(to)) = (from, to) else {
        return Some(value.clone());
    };
    if from == to {
        return Some(value.clone());
    }
    let number = value.number()?;
    if is_temperature_unit(from) && is_temperature_unit(to) {
        return convert_temperature(number, from, to).map(CapabilityValue::Number);
    }
    let (from_dimension, from_factor) = linear_unit(from)?;
    let (to_dimension, to_factor) = linear_unit(to)?;
    if from_dimension != to_dimension {
        return None;
    }
    let converted = number * from_factor / to_factor;
    converted
        .is_finite()
        .then_some(CapabilityValue::Number(converted))
}

fn convert_temperature(value: f64, from: &str, to: &str) -> Option<f64> {
    let celsius = match from {
        "°C" | "C" => value,
        "°F" | "F" => (value - 32.0) * 5.0 / 9.0,
        "K" => value - 273.15,
        _ => return None,
    };
    let converted = match to {
        "°C" | "C" => celsius,
        "°F" | "F" => celsius * 9.0 / 5.0 + 32.0,
        "K" => celsius + 273.15,
        _ => return None,
    };
    converted.is_finite().then_some(converted)
}

fn is_temperature_unit(unit: &str) -> bool {
    matches!(unit, "°C" | "C" | "°F" | "F" | "K")
}

fn linear_unit(unit: &str) -> Option<(&'static str, f64)> {
    Some(match unit.trim() {
        "%" => ("ratio", 0.01),
        "Pa" => ("pressure", 1.0),
        "hPa" | "mbar" => ("pressure", 100.0),
        "kPa" => ("pressure", 1_000.0),
        "bar" => ("pressure", 100_000.0),
        "mmHg" => ("pressure", 133.322_387_415),
        "W" => ("power", 1.0),
        "kW" => ("power", 1_000.0),
        "MW" => ("power", 1_000_000.0),
        "Wh" => ("energy", 1.0),
        "kWh" => ("energy", 1_000.0),
        "MWh" => ("energy", 1_000_000.0),
        "V" => ("voltage", 1.0),
        "mV" => ("voltage", 0.001),
        "A" => ("current", 1.0),
        "mA" => ("current", 0.001),
        "Hz" => ("frequency", 1.0),
        "kHz" => ("frequency", 1_000.0),
        "MHz" => ("frequency", 1_000_000.0),
        "mm" => ("length", 0.001),
        "cm" => ("length", 0.01),
        "m" => ("length", 1.0),
        "km" => ("length", 1_000.0),
        "in" => ("length", 0.0254),
        "ft" => ("length", 0.3048),
        "mi" => ("length", 1_609.344),
        "m/s" => ("speed", 1.0),
        "km/h" => ("speed", 1.0 / 3.6),
        "mph" => ("speed", 0.44704),
        "mL" => ("volume", 0.001),
        "L" | "l" => ("volume", 1.0),
        "m³" | "m3" => ("volume", 1_000.0),
        "gal" => ("volume", 3.785_411_784),
        "g" => ("mass", 0.001),
        "kg" => ("mass", 1.0),
        "lb" => ("mass", 0.453_592_37),
        "oz" => ("mass", 0.028_349_523_125),
        "B" => ("data", 1.0),
        "kB" => ("data", 1_000.0),
        "MB" => ("data", 1_000_000.0),
        "GB" => ("data", 1_000_000_000.0),
        "KiB" => ("data", 1_024.0),
        "MiB" => ("data", 1_048_576.0),
        "GiB" => ("data", 1_073_741_824.0),
        "s" => ("duration", 1.0),
        "min" => ("duration", 60.0),
        "h" => ("duration", 3_600.0),
        "d" => ("duration", 86_400.0),
        "ppm" => ("concentration_ppm", 1.0),
        "ppb" => ("concentration_ppb", 1.0),
        "µg/m³" | "ug/m3" => ("mass_concentration", 1.0),
        "mg/m³" | "mg/m3" => ("mass_concentration", 1_000.0),
        "lx" => ("illuminance", 1.0),
        "dB" => ("sound", 1.0),
        "°" => ("angle", 1.0),
        "rad" => ("angle", 180.0 / std::f64::consts::PI),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_compatible_units() {
        let fahrenheit = convert(&CapabilityValue::Number(77.0), Some("°F"), Some("°C"))
            .expect("temperature conversion");
        assert!(
            fahrenheit
                .number()
                .is_some_and(|value| (value - 25.0).abs() < 1e-9)
        );
        assert_eq!(
            convert(&CapabilityValue::Number(2.4), Some("kW"), Some("W")),
            Some(CapabilityValue::Number(2400.0))
        );
        assert_eq!(
            convert(&CapabilityValue::Number(101.3), Some("kPa"), Some("hPa")),
            Some(CapabilityValue::Number(1013.0))
        );
    }

    #[test]
    fn rejects_incompatible_or_non_numeric_values() {
        assert!(convert(&CapabilityValue::Number(2.0), Some("kW"), Some("°C")).is_none());
        assert!(convert(&CapabilityValue::Text("on".into()), Some("W"), Some("kW")).is_none());
    }
}
