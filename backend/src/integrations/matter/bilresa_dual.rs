use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

pub(super) const PRODUCT_ID: u16 = 0x8001;
pub(super) const MODEL: &str = "BILRESA dual button";

pub(super) fn seed_observations() -> Vec<ObservedCapability> {
    (1..=2)
        .map(|endpoint| ObservedCapability {
            name: Some(format!("Button {endpoint}")),
            kind: CapabilityKind::ButtonEvent,
            value: CapabilityValue::Text("idle".into()),
            unit: None,
            writable: false,
            options: [
                "press",
                "double_press",
                "triple_press",
                "long_press",
                "long_release",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        })
        .collect()
}

pub(super) fn apply(
    product_id: Option<u16>,
    endpoint: u16,
    mut observation: ObservedCapability,
) -> ObservedCapability {
    if product_id != Some(PRODUCT_ID) || observation.kind != CapabilityKind::ButtonEvent {
        return observation;
    }
    if matches!(endpoint, 1 | 2) {
        observation.name = Some(format!("Button {endpoint}"));
    }
    observation
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(name: &str) -> ObservedCapability {
        ObservedCapability {
            name: Some(name.into()),
            kind: CapabilityKind::ButtonEvent,
            value: CapabilityValue::Text("double_press".into()),
            unit: None,
            writable: false,
            options: vec!["press".into(), "double_press".into(), "long_press".into()],
        }
    }

    #[test]
    fn names_both_physical_buttons_from_their_matter_endpoints() {
        assert_eq!(
            apply(Some(PRODUCT_ID), 1, event("Switch 1"))
                .name
                .as_deref(),
            Some("Button 1")
        );
        assert_eq!(
            apply(Some(PRODUCT_ID), 2, event("Switch 2"))
                .name
                .as_deref(),
            Some("Button 2")
        );
    }

    #[test]
    fn leaves_other_products_capability_kinds_and_endpoints_unchanged() {
        let other_product = apply(Some(0x1234), 1, event("Original"));
        let other_endpoint = apply(Some(PRODUCT_ID), 3, event("Original"));
        let mut battery = event("Battery");
        battery.kind = CapabilityKind::Battery;
        let battery = apply(Some(PRODUCT_ID), 1, battery);

        assert_eq!(other_product.name.as_deref(), Some("Original"));
        assert_eq!(other_endpoint.name.as_deref(), Some("Original"));
        assert_eq!(battery.name.as_deref(), Some("Battery"));
    }

    #[test]
    fn seeds_two_neutral_event_capabilities_without_inventing_an_action() {
        let observations = seed_observations();

        assert_eq!(observations.len(), 2);
        assert_eq!(observations[0].name.as_deref(), Some("Button 1"));
        assert_eq!(observations[1].name.as_deref(), Some("Button 2"));
        assert!(observations.iter().all(|observation| {
            observation.kind == CapabilityKind::ButtonEvent
                && observation.value == CapabilityValue::Text("idle".into())
                && !observation.writable
        }));
    }
}
