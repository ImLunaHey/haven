use crate::{domain::CapabilityKind, integrations::ObservedCapability};

const IKEA_VENDOR_ID: u16 = 0x117C;
const ALPSTUGA_PRODUCT_ID: u16 = 0x3001;

pub(super) fn apply(
    vendor_id: Option<u16>,
    product_id: Option<u16>,
    mut observation: ObservedCapability,
) -> ObservedCapability {
    if vendor_id == Some(IKEA_VENDOR_ID)
        && product_id == Some(ALPSTUGA_PRODUCT_ID)
        && observation.kind == CapabilityKind::Switch
    {
        observation.name = Some("Display".into());
    }
    observation
}

#[cfg(test)]
mod tests {
    use crate::domain::CapabilityValue;

    use super::*;

    fn switch() -> ObservedCapability {
        ObservedCapability {
            name: None,
            kind: CapabilityKind::Switch,
            value: CapabilityValue::Boolean(true),
            unit: None,
            writable: true,
            options: vec![],
        }
    }

    #[test]
    fn names_alpstuga_dead_front_control_as_its_display() {
        let observation = apply(Some(IKEA_VENDOR_ID), Some(ALPSTUGA_PRODUCT_ID), switch());

        assert_eq!(observation.name.as_deref(), Some("Display"));
    }

    #[test]
    fn leaves_other_matter_switches_protocol_independent() {
        let observation = apply(Some(IKEA_VENDOR_ID), Some(0x1000), switch());

        assert!(observation.name.is_none());
    }
}
