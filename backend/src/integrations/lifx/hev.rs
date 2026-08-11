use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Result, ensure};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HevCycle {
    pub duration_seconds: u32,
    pub remaining_seconds: u32,
    pub last_power: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HevConfiguration {
    pub indication: bool,
    pub duration_seconds: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HevStatus {
    pub cycle: HevCycle,
    pub configuration: Option<HevConfiguration>,
    pub last_result: Option<HevCycleResult>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HevCycleResult {
    Success,
    Busy,
    InterruptedByReset,
    InterruptedByHomeKit,
    InterruptedByLan,
    InterruptedByCloud,
    None,
    Unknown(u8),
}

impl HevCycle {
    pub(super) fn decode(payload: &[u8]) -> Result<Self> {
        ensure!(payload.len() >= 9, "LIFX HEV cycle state was truncated");
        Ok(Self {
            duration_seconds: read_u32(payload, 0),
            remaining_seconds: read_u32(payload, 4),
            last_power: payload[8] != 0,
        })
    }
}

impl HevConfiguration {
    pub(super) fn decode(payload: &[u8]) -> Result<Self> {
        ensure!(
            payload.len() >= 5,
            "LIFX HEV cycle configuration was truncated"
        );
        Ok(Self {
            indication: payload[0] != 0,
            duration_seconds: read_u32(payload, 1),
        })
    }
}

impl HevCycleResult {
    pub(super) fn decode(payload: &[u8]) -> Result<Self> {
        let value = *payload
            .first()
            .ok_or_else(|| anyhow::anyhow!("LIFX HEV cycle result was truncated"))?;
        Ok(match value {
            0 => Self::Success,
            1 => Self::Busy,
            2 => Self::InterruptedByReset,
            3 => Self::InterruptedByHomeKit,
            4 => Self::InterruptedByLan,
            5 => Self::InterruptedByCloud,
            255 => Self::None,
            value => Self::Unknown(value),
        })
    }

    fn label(self) -> String {
        match self {
            Self::Success => "completed".into(),
            Self::Busy => "busy".into(),
            Self::InterruptedByReset => "interrupted by reset".into(),
            Self::InterruptedByHomeKit => "interrupted by HomeKit".into(),
            Self::InterruptedByLan => "interrupted by local control".into(),
            Self::InterruptedByCloud => "interrupted by cloud control".into(),
            Self::None => "not run".into(),
            Self::Unknown(value) => format!("unknown ({value})"),
        }
    }
}

pub(super) fn observations(status: &HevStatus) -> Vec<ObservedCapability> {
    let mut values = vec![
        observation(
            "Sanitising cycle",
            CapabilityKind::SanitisingCycle,
            CapabilityValue::Boolean(status.cycle.remaining_seconds > 0),
            None,
            true,
        ),
        observation(
            "Sanitising cycle remaining",
            CapabilityKind::Duration,
            CapabilityValue::Number(f64::from(status.cycle.remaining_seconds)),
            Some("s"),
            false,
        ),
    ];
    if let Some(configuration) = &status.configuration {
        values.extend([
            observation(
                "Sanitising duration",
                CapabilityKind::SanitisingDuration,
                CapabilityValue::Number(f64::from(configuration.duration_seconds)),
                Some("s"),
                true,
            ),
            observation(
                "Completion indication",
                CapabilityKind::SanitisingIndicator,
                CapabilityValue::Boolean(configuration.indication),
                None,
                true,
            ),
        ]);
    }
    if let Some(result) = status.last_result {
        values.push(observation(
            "Last sanitising result",
            CapabilityKind::Enumeration,
            CapabilityValue::Text(result.label()),
            None,
            false,
        ));
    }
    values
}

fn observation(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
    writable: bool,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable,
        options: Vec::new(),
    }
}

fn read_u32(payload: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        payload[offset],
        payload[offset + 1],
        payload[offset + 2],
        payload[offset + 3],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_complete_hev_state() {
        let mut cycle = Vec::new();
        cycle.extend_from_slice(&3_600_u32.to_le_bytes());
        cycle.extend_from_slice(&1_800_u32.to_le_bytes());
        cycle.push(1);
        assert_eq!(
            HevCycle::decode(&cycle).expect("cycle"),
            HevCycle {
                duration_seconds: 3_600,
                remaining_seconds: 1_800,
                last_power: true,
            }
        );
        let mut configuration = vec![1];
        configuration.extend_from_slice(&7_200_u32.to_le_bytes());
        assert_eq!(
            HevConfiguration::decode(&configuration).expect("configuration"),
            HevConfiguration {
                indication: true,
                duration_seconds: 7_200,
            }
        );
        assert_eq!(
            HevCycleResult::decode(&[4]).expect("result"),
            HevCycleResult::InterruptedByLan
        );
    }

    #[test]
    fn maps_hev_controls_only_when_the_device_reports_them() {
        let mapped = observations(&HevStatus {
            cycle: HevCycle {
                duration_seconds: 3_600,
                remaining_seconds: 300,
                last_power: false,
            },
            configuration: Some(HevConfiguration {
                indication: true,
                duration_seconds: 3_600,
            }),
            last_result: Some(HevCycleResult::Success),
        });
        assert_eq!(mapped.len(), 5);
        assert!(mapped.iter().any(|value| {
            value.kind == CapabilityKind::SanitisingCycle
                && value.value == CapabilityValue::Boolean(true)
        }));
        assert!(mapped.iter().any(|value| {
            value.kind == CapabilityKind::Enumeration
                && value.value == CapabilityValue::Text("completed".into())
        }));
    }
}
