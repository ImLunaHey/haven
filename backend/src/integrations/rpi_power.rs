use std::path::{Path, PathBuf};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

const HWMON_ROOT: &str = "/sys/class/hwmon";
const LEGACY_PATH: &str = "/sys/devices/platform/soc/soc:firmware/get_throttled";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PowerSource {
    Hwmon(PathBuf),
    Legacy(PathBuf),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PowerStatus {
    pub under_voltage: bool,
    pub under_voltage_occurred: bool,
    pub frequency_capped: bool,
    pub frequency_capped_occurred: bool,
    pub throttled: bool,
    pub throttled_occurred: bool,
    pub soft_temperature_limit: bool,
    pub soft_temperature_limit_occurred: bool,
}

pub fn discover() -> Option<PowerSource> {
    discover_in(Path::new(HWMON_ROOT), Path::new(LEGACY_PATH))
}

fn discover_in(hwmon_root: &Path, legacy_path: &Path) -> Option<PowerSource> {
    if let Ok(entries) = std::fs::read_dir(hwmon_root) {
        for entry in entries.flatten() {
            let directory = entry.path();
            let Ok(name) = std::fs::read_to_string(directory.join("name")) else {
                continue;
            };
            if name.trim() == "rpi_volt" && directory.join("in0_lcrit_alarm").is_file() {
                return Some(PowerSource::Hwmon(directory.join("in0_lcrit_alarm")));
            }
        }
    }
    legacy_path
        .is_file()
        .then(|| PowerSource::Legacy(legacy_path.to_owned()))
}

pub fn read(source: &PowerSource) -> anyhow::Result<PowerStatus> {
    let raw = match source {
        PowerSource::Hwmon(path) => {
            let alarm = std::fs::read_to_string(path)?;
            let active = alarm.trim() == "1";
            return Ok(PowerStatus {
                under_voltage: active,
                under_voltage_occurred: active,
                ..PowerStatus::default()
            });
        }
        PowerSource::Legacy(path) => std::fs::read_to_string(path)?,
    };
    parse_legacy(&raw)
}

fn parse_legacy(raw: &str) -> anyhow::Result<PowerStatus> {
    let raw = raw.trim().strip_prefix("0x").unwrap_or(raw.trim());
    anyhow::ensure!(
        !raw.is_empty() && raw.len() <= 8,
        "invalid get_throttled value"
    );
    let bits = u32::from_str_radix(raw, 16)?;
    Ok(PowerStatus {
        under_voltage: bits & (1 << 0) != 0,
        frequency_capped: bits & (1 << 1) != 0,
        throttled: bits & (1 << 2) != 0,
        soft_temperature_limit: bits & (1 << 3) != 0,
        under_voltage_occurred: bits & (1 << 16) != 0,
        frequency_capped_occurred: bits & (1 << 17) != 0,
        throttled_occurred: bits & (1 << 18) != 0,
        soft_temperature_limit_occurred: bits & (1 << 19) != 0,
    })
}

pub fn observations(status: PowerStatus) -> Vec<ObservedCapability> {
    let problem = status.under_voltage || status.under_voltage_occurred;
    vec![
        boolean("Under-voltage detected", CapabilityKind::Problem, problem),
        boolean(
            "Under-voltage now",
            CapabilityKind::PowerDetected,
            status.under_voltage,
        ),
        boolean("CPU throttled", CapabilityKind::Problem, status.throttled),
        boolean(
            "CPU throttled before",
            CapabilityKind::Problem,
            status.throttled_occurred,
        ),
        boolean(
            "Frequency capped",
            CapabilityKind::Problem,
            status.frequency_capped,
        ),
        boolean(
            "Frequency capped before",
            CapabilityKind::Problem,
            status.frequency_capped_occurred,
        ),
        boolean(
            "Thermal soft limit",
            CapabilityKind::Heat,
            status.soft_temperature_limit,
        ),
        boolean(
            "Thermal soft limit before",
            CapabilityKind::Heat,
            status.soft_temperature_limit_occurred,
        ),
        boolean("Power supply healthy", CapabilityKind::Safety, !problem),
    ]
}

fn boolean(name: &str, kind: CapabilityKind, value: bool) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Boolean(value),
        unit: None,
        writable: false,
        options: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_current_and_sticky_firmware_flags() {
        let status = parse_legacy("0x50005\n").expect("valid firmware value");
        assert!(status.under_voltage);
        assert!(status.throttled);
        assert!(status.under_voltage_occurred);
        assert!(status.throttled_occurred);
        assert!(!status.frequency_capped);
        assert!(observations(status).iter().any(|item| {
            item.name.as_deref() == Some("Under-voltage detected")
                && item.value == CapabilityValue::Boolean(true)
        }));
    }

    #[test]
    fn rejects_malformed_firmware_values() {
        assert!(parse_legacy("").is_err());
        assert!(parse_legacy("not-hex").is_err());
        assert!(parse_legacy("123456789").is_err());
    }

    #[test]
    fn detects_new_hwmon_before_the_legacy_interface() {
        let root = std::env::temp_dir().join(format!("haven-rpi-power-{}", uuid::Uuid::new_v4()));
        let hwmon = root.join("hwmon0");
        std::fs::create_dir_all(&hwmon).expect("create hwmon fixture");
        std::fs::write(hwmon.join("name"), "rpi_volt\n").expect("write name");
        std::fs::write(hwmon.join("in0_lcrit_alarm"), "1\n").expect("write alarm");
        let legacy = root.join("get_throttled");
        std::fs::write(&legacy, "0x0\n").expect("write legacy");

        let source = discover_in(&root, &legacy).expect("power source");
        assert!(matches!(source, PowerSource::Hwmon(_)));
        assert!(read(&source).expect("status").under_voltage);
        std::fs::remove_dir_all(root).expect("remove fixture");
    }
}
