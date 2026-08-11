use matter_codec::{Tag, Value};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

const CUMULATIVE_IMPORTED: u32 = 0x0001;
const CUMULATIVE_EXPORTED: u32 = 0x0002;
const MILLIWATT_HOURS_PER_KILOWATT_HOUR: f64 = 1_000_000.0;

pub(super) fn observation(attribute: u32, value: &Value) -> Option<ObservedCapability> {
    let name = match attribute {
        CUMULATIVE_IMPORTED => None,
        CUMULATIVE_EXPORTED => Some("Energy exported".to_owned()),
        _ => return None,
    };
    let energy_mwh = energy_field(value)?;
    if energy_mwh < 0 {
        return None;
    }
    Some(ObservedCapability {
        name,
        kind: CapabilityKind::Energy,
        value: CapabilityValue::Number(energy_mwh as f64 / MILLIWATT_HOURS_PER_KILOWATT_HOUR),
        unit: Some("kWh".to_owned()),
        writable: false,
        options: Vec::new(),
    })
}

fn energy_field(value: &Value) -> Option<i64> {
    let Value::Structure(fields) = value else {
        return None;
    };
    fields.iter().find_map(|(tag, value)| {
        if *tag != Tag::Context(0) {
            return None;
        }
        match value {
            Value::Int(value) => Some(*value),
            Value::Uint(value) => i64::try_from(*value).ok(),
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_cumulative_imported_energy_from_milliwatt_hours() {
        let value = Value::Structure(vec![
            (Tag::Context(0), Value::Int(3_250_000)),
            (Tag::Context(1), Value::Uint(10)),
        ]);
        let observation = observation(CUMULATIVE_IMPORTED, &value).expect("energy observation");
        assert_eq!(observation.kind, CapabilityKind::Energy);
        assert_eq!(observation.value, CapabilityValue::Number(3.25));
        assert_eq!(observation.unit.as_deref(), Some("kWh"));
        assert!(observation.name.is_none());
    }

    #[test]
    fn distinguishes_exported_energy_and_rejects_invalid_measurements() {
        let exported = observation(
            CUMULATIVE_EXPORTED,
            &Value::Structure(vec![(Tag::Context(0), Value::Uint(500_000))]),
        )
        .expect("export observation");
        assert_eq!(exported.name.as_deref(), Some("Energy exported"));
        assert_eq!(exported.value, CapabilityValue::Number(0.5));
        assert!(observation(CUMULATIVE_IMPORTED, &Value::Int(5)).is_none());
        assert!(
            observation(
                CUMULATIVE_IMPORTED,
                &Value::Structure(vec![(Tag::Context(0), Value::Int(-1))]),
            )
            .is_none()
        );
    }
}
