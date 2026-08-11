use crate::domain::{VirtualDeviceTemplate, VirtualDeviceTemplateInfo};
use VirtualDeviceTemplate::*;

type TemplateDescriptor = (VirtualDeviceTemplate, &'static str, &'static str);

const TEMPLATES: &[TemplateDescriptor] = &[
    (Light, "Light", "Dimmable light with live power use"),
    (
        WallSwitch,
        "Wall switch",
        "Four relay channels with native haptics and button backlight colours",
    ),
    (
        LightStrip,
        "Light strip",
        "Addressable colour zones with a native moving firmware effect",
    ),
    (
        MatrixLight,
        "Matrix light",
        "Two positioned colour panels for testing pixel scenes and automations",
    ),
    (
        ClimateSensor,
        "Climate sensor",
        "Smooth temperature and humidity readings",
    ),
    (
        PresenceSensor,
        "Presence sensor",
        "Controllable occupancy and motion for testing rules",
    ),
    (
        SmartPlug,
        "Smart plug",
        "Switchable outlet with power and energy",
    ),
    (Fan, "Fan", "On/off and variable-speed fan"),
    (Lock, "Door lock", "Lock state and battery level"),
    (
        ContactSensor,
        "Contact sensor",
        "Open/closed state and battery level",
    ),
    (Camera, "Camera", "Local test preview and motion events"),
    (
        RobotVacuum,
        "Robot vacuum",
        "Cleaning, room selection and dock controls",
    ),
    (RobotMower, "Robot mower", "Mowing, pause and dock controls"),
    (
        EnergyMeter,
        "Energy meter",
        "Live whole-home power and accumulated energy",
    ),
    (
        InputBoolean,
        "Toggle helper",
        "A persisted boolean for automations",
    ),
    (
        InputNumber,
        "Number helper",
        "A constrained persisted number",
    ),
    (
        InputDatetime,
        "Date & time helper",
        "A persisted date, time, or both",
    ),
    (
        InputSelect,
        "Choice helper",
        "A persisted choice from configured options",
    ),
    (InputText, "Text helper", "A validated persisted text value"),
    (
        InputButton,
        "Button helper",
        "A stateless automation trigger",
    ),
    (Counter, "Counter", "A bounded persisted counter"),
    (
        Threshold,
        "Threshold",
        "A binary value derived from a numeric source",
    ),
    (
        MinMax,
        "Min/max",
        "Minimum, maximum, mean, median, sum or range across sources",
    ),
    (
        Derivative,
        "Derivative",
        "Rate of change for a numeric source",
    ),
    (
        Integral,
        "Integral",
        "Trapezoidal accumulation for a numeric source",
    ),
    (
        Statistics,
        "Statistics",
        "Rolling statistics over a numeric source",
    ),
    (
        Filter,
        "Filter",
        "A rolling mean that smooths a numeric source",
    ),
    (Trend, "Trend", "A binary rising or falling trend detector"),
    (
        Group,
        "Group",
        "Any/all aggregation across boolean capabilities",
    ),
    (
        MoldIndicator,
        "Mold indicator",
        "Local mold-risk calculation from climate sources",
    ),
    (
        Compensation,
        "Compensation",
        "Polynomial correction for a numeric source",
    ),
    (
        Bayesian,
        "Bayesian sensor",
        "Weighted probability across observations",
    ),
    (
        Proximity,
        "Proximity",
        "Nearest absolute distance across numeric sources",
    ),
    (
        UtilityMeter,
        "Utility meter",
        "Positive consumption accumulated from a total",
    ),
    (
        HistoryStats,
        "History stats",
        "Time, count or ratio from persisted state history",
    ),
    (
        Template,
        "Template",
        "Safe structured aggregation without user code",
    ),
    (
        TimesOfDay,
        "Times of day",
        "A timezone-aware active time range",
    ),
    (
        Workday,
        "Workday",
        "Configured weekdays with date exclusions",
    ),
    (Holiday, "Holiday", "Configured local calendar dates"),
    (Random, "Random", "A bounded value refreshed each minute"),
    (
        GenericThermostat,
        "Generic thermostat",
        "Hysteresis control for a heating capability",
    ),
    (
        GenericHygrostat,
        "Generic hygrostat",
        "Hysteresis control for a humidity capability",
    ),
    (
        Timer,
        "Timer",
        "A persisted start, pause and cancel countdown",
    ),
    (
        Alert,
        "Alert",
        "A source-backed internal notification alert",
    ),
];

pub fn virtual_device_templates() -> Vec<VirtualDeviceTemplateInfo> {
    TEMPLATES
        .iter()
        .map(|&(id, name, description)| VirtualDeviceTemplateInfo {
            id,
            name: name.into(),
            description: description.into(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn template_catalog_has_unique_ids_and_names() {
        let templates = virtual_device_templates();
        let names = templates
            .iter()
            .map(|item| item.name.as_str())
            .collect::<HashSet<_>>();

        assert!(templates.iter().enumerate().all(|(index, item)| {
            templates
                .iter()
                .take(index)
                .all(|other| other.id != item.id)
        }));
        assert_eq!(names.len(), templates.len());
        assert!(templates.len() >= 40);
    }
}
