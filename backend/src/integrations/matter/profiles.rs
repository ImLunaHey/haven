use crate::{domain::CapabilityKind, integrations::ObservedCapability};

const IKEA_VENDOR_ID: u16 = 0x117C;
const ALPSTUGA_PRODUCT_ID: u16 = 0x3001;
const KLIPPBOK_PRODUCT_ID: u16 = 0x8006;

pub(super) struct Seed {
    pub(super) manufacturer: &'static str,
    pub(super) model: &'static str,
    pub(super) observations: Vec<ObservedCapability>,
}

pub(super) fn seed(vendor_id: Option<u16>, product_id: Option<u16>) -> Option<Seed> {
    if vendor_id != Some(IKEA_VENDOR_ID) || product_id != Some(super::bilresa_dual::PRODUCT_ID) {
        return None;
    }
    Some(Seed {
        manufacturer: "IKEA of Sweden",
        model: super::bilresa_dual::MODEL,
        observations: super::bilresa_dual::seed_observations(),
    })
}

pub(super) fn apply(
    vendor_id: Option<u16>,
    product_id: Option<u16>,
    endpoint: u16,
    mut observation: ObservedCapability,
) -> ObservedCapability {
    if vendor_id == Some(IKEA_VENDOR_ID)
        && product_id == Some(ALPSTUGA_PRODUCT_ID)
        && observation.kind == CapabilityKind::Switch
    {
        observation.name = Some("Display".into());
    }
    if vendor_id == Some(IKEA_VENDOR_ID)
        && product_id == Some(KLIPPBOK_PRODUCT_ID)
        && observation.kind == CapabilityKind::GenericBoolean
    {
        observation.kind = CapabilityKind::MoistureDetected;
        observation.name = Some("Water leak".into());
    }
    if vendor_id == Some(IKEA_VENDOR_ID) {
        observation = super::bilresa::apply(product_id, endpoint, observation);
        observation = super::bilresa_dual::apply(product_id, endpoint, observation);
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

    fn boolean_state() -> ObservedCapability {
        ObservedCapability {
            name: None,
            kind: CapabilityKind::GenericBoolean,
            value: CapabilityValue::Boolean(false),
            unit: None,
            writable: false,
            options: vec![],
        }
    }

    #[test]
    fn names_alpstuga_dead_front_control_as_its_display() {
        let observation = apply(Some(IKEA_VENDOR_ID), Some(ALPSTUGA_PRODUCT_ID), 1, switch());

        assert_eq!(observation.name.as_deref(), Some("Display"));
    }

    #[test]
    fn leaves_other_matter_switches_protocol_independent() {
        let observation = apply(Some(IKEA_VENDOR_ID), Some(0x1000), 1, switch());

        assert!(observation.name.is_none());
    }

    #[test]
    fn maps_klippbok_boolean_state_to_a_water_leak_alarm() {
        let observation = apply(
            Some(IKEA_VENDOR_ID),
            Some(KLIPPBOK_PRODUCT_ID),
            1,
            boolean_state(),
        );

        assert_eq!(observation.kind, CapabilityKind::MoistureDetected);
        assert_eq!(observation.name.as_deref(), Some("Water leak"));
        assert_eq!(observation.value, CapabilityValue::Boolean(false));
    }

    #[test]
    fn leaves_unknown_boolean_state_clusters_generic() {
        let observation = apply(Some(IKEA_VENDOR_ID), Some(0x9000), 1, boolean_state());

        assert_eq!(observation.kind, CapabilityKind::GenericBoolean);
        assert!(observation.name.is_none());
    }

    #[test]
    fn seeds_only_the_known_dual_button_profile() {
        let profile_seed = seed(
            Some(IKEA_VENDOR_ID),
            Some(crate::integrations::matter::bilresa_dual::PRODUCT_ID),
        )
        .expect("dual button seed");

        assert_eq!(profile_seed.manufacturer, "IKEA of Sweden");
        assert_eq!(profile_seed.model, "BILRESA dual button");
        assert_eq!(profile_seed.observations.len(), 2);
        assert!(seed(Some(IKEA_VENDOR_ID), Some(0x9999)).is_none());
        assert!(
            seed(
                Some(0x9999),
                Some(crate::integrations::matter::bilresa_dual::PRODUCT_ID)
            )
            .is_none()
        );
    }
}
