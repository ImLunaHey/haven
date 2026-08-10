#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ZigbeeQuirk {
    Aqara,
    Ikea,
    Sonoff,
}

impl ZigbeeQuirk {
    pub(super) const fn configures_reporting(self) -> bool {
        !matches!(self, Self::Aqara)
    }
}

pub(super) fn detect(manufacturer: Option<&str>, model: Option<&str>) -> Option<ZigbeeQuirk> {
    let manufacturer = manufacturer.unwrap_or_default().to_ascii_lowercase();
    let model = model.unwrap_or_default().to_ascii_lowercase();
    if manufacturer.contains("lumi") || manufacturer.contains("aqara") || model.starts_with("lumi.")
    {
        Some(ZigbeeQuirk::Aqara)
    } else if manufacturer.contains("ikea") || model.starts_with("tradfri") {
        Some(ZigbeeQuirk::Ikea)
    } else if manufacturer.contains("sonoff")
        || manufacturer.contains("ewelink")
        || model.starts_with("snzb-")
    {
        Some(ZigbeeQuirk::Sonoff)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_only_bounded_manufacturer_quirks() {
        assert_eq!(
            detect(Some("LUMI"), Some("lumi.weather")),
            Some(ZigbeeQuirk::Aqara)
        );
        assert_eq!(
            detect(Some("IKEA of Sweden"), Some("TRADFRI bulb E27")),
            Some(ZigbeeQuirk::Ikea)
        );
        assert_eq!(
            detect(Some("eWeLink"), Some("SNZB-02D")),
            Some(ZigbeeQuirk::Sonoff)
        );
        assert_eq!(detect(Some("Unknown"), Some("Sensor")), None);
    }
}
