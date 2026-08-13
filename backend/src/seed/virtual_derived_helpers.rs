use uuid::Uuid;

use crate::domain::{
    Capability, CapabilityKind, CapabilityValue, Device, DeviceMetadata, HelperDefinition,
    HelperKind, HelperOptions, VirtualDeviceTemplate,
};

use VirtualDeviceTemplate::*;

#[derive(Clone)]
struct DerivedSpec {
    protocol: &'static str,
    output_kind: CapabilityKind,
    helper_kind: HelperKind,
    boolean_output: bool,
}

const fn spec(
    protocol: &'static str,
    output_kind: CapabilityKind,
    helper_kind: HelperKind,
    boolean_output: bool,
) -> DerivedSpec {
    DerivedSpec {
        protocol,
        output_kind,
        helper_kind,
        boolean_output,
    }
}

const DERIVED_SPECS: &[(VirtualDeviceTemplate, DerivedSpec)] = &[
    (
        Threshold,
        spec(
            "threshold",
            CapabilityKind::GenericBoolean,
            HelperKind::Threshold,
            true,
        ),
    ),
    (
        MinMax,
        spec("min_max", CapabilityKind::Count, HelperKind::MinMax, false),
    ),
    (
        Derivative,
        spec(
            "derivative",
            CapabilityKind::Count,
            HelperKind::Derivative,
            false,
        ),
    ),
    (
        Integral,
        spec(
            "integration",
            CapabilityKind::Count,
            HelperKind::Integral,
            false,
        ),
    ),
    (
        Statistics,
        spec(
            "statistics",
            CapabilityKind::Count,
            HelperKind::Statistics,
            false,
        ),
    ),
    (
        Filter,
        spec("filter", CapabilityKind::Count, HelperKind::Filter, false),
    ),
    (
        Trend,
        spec(
            "trend",
            CapabilityKind::GenericBoolean,
            HelperKind::Trend,
            true,
        ),
    ),
    (
        Group,
        spec(
            "group",
            CapabilityKind::GenericBoolean,
            HelperKind::Group,
            true,
        ),
    ),
    (
        MoldIndicator,
        spec(
            "mold_indicator",
            CapabilityKind::Count,
            HelperKind::MoldIndicator,
            false,
        ),
    ),
    (
        Compensation,
        spec(
            "compensation",
            CapabilityKind::Count,
            HelperKind::Compensation,
            false,
        ),
    ),
    (
        Bayesian,
        spec(
            "bayesian",
            CapabilityKind::GenericBoolean,
            HelperKind::Bayesian,
            true,
        ),
    ),
    (
        Proximity,
        spec(
            "proximity",
            CapabilityKind::Count,
            HelperKind::Proximity,
            false,
        ),
    ),
    (
        UtilityMeter,
        spec(
            "utility_meter",
            CapabilityKind::Energy,
            HelperKind::UtilityMeter,
            false,
        ),
    ),
    (
        HistoryStats,
        spec(
            "history_stats",
            CapabilityKind::Count,
            HelperKind::HistoryStats,
            false,
        ),
    ),
    (
        Template,
        spec(
            "template",
            CapabilityKind::Count,
            HelperKind::Template,
            false,
        ),
    ),
    (
        TimesOfDay,
        spec(
            "tod",
            CapabilityKind::GenericBoolean,
            HelperKind::TimesOfDay,
            true,
        ),
    ),
    (
        Workday,
        spec(
            "workday",
            CapabilityKind::GenericBoolean,
            HelperKind::Workday,
            true,
        ),
    ),
    (
        Holiday,
        spec(
            "holiday",
            CapabilityKind::GenericBoolean,
            HelperKind::Holiday,
            true,
        ),
    ),
    (
        Random,
        spec("random", CapabilityKind::Count, HelperKind::Random, false),
    ),
    (
        Alert,
        spec(
            "alert",
            CapabilityKind::GenericBoolean,
            HelperKind::Alert,
            true,
        ),
    ),
];

pub(super) fn build(
    template: VirtualDeviceTemplate,
    room_id: Uuid,
    name: &str,
    helper: HelperOptions,
) -> Option<Device> {
    let spec = derived_spec(template)?;
    let helper = if template == VirtualDeviceTemplate::MoldIndicator {
        HelperOptions {
            unit: Some("%".into()),
            ..helper
        }
    } else {
        helper
    };
    let value = if spec.boolean_output {
        CapabilityValue::Boolean(false)
    } else {
        CapabilityValue::Number(0.0)
    };
    Some(derived_helper_device(room_id, name, spec, value, helper))
}

fn derived_spec(template: VirtualDeviceTemplate) -> Option<DerivedSpec> {
    DERIVED_SPECS
        .iter()
        .find(|(candidate, _)| *candidate == template)
        .map(|(_, spec)| spec.clone())
}

fn derived_helper_device(
    room_id: Uuid,
    name: &str,
    spec: DerivedSpec,
    value: CapabilityValue,
    helper: HelperOptions,
) -> Device {
    let unit = helper.unit.clone();
    Device {
        id: Uuid::new_v4(),
        room_id: Some(room_id),
        name: name.into(),
        available: true,
        capabilities: vec![Capability {
            id: Uuid::new_v4(),
            kind: spec.output_kind,
            name: "Value".into(),
            writable: false,
            unit,
            value,
            state_class: None,
            options: vec![],
            constraints: None,
        }],
        metadata: DeviceMetadata {
            protocol: Some(spec.protocol.into()),
            integration: Some("helper".into()),
            control_policy: None,
            helper: Some(HelperDefinition {
                kind: spec.helper_kind,
                source_capability_ids: helper.source_capability_ids.unwrap_or_default(),
                mode: helper.mode,
                lower: helper.lower,
                upper: helper.upper,
                window: helper.window.unwrap_or(20),
                coefficients: helper.coefficients.unwrap_or_default(),
                options: helper.options.unwrap_or_default(),
                timezone: helper.timezone,
                output_capability_id: None,
                actuator_capability_id: helper.actuator_capability_id,
            }),
            ..DeviceMetadata::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_typed_derived_helper() {
        let source = Uuid::new_v4();
        let statistics = build(
            VirtualDeviceTemplate::Statistics,
            Uuid::new_v4(),
            "Average",
            HelperOptions {
                source_capability_ids: Some(vec![source]),
                mode: Some("mean".into()),
                ..HelperOptions::default()
            },
        )
        .unwrap();
        assert_eq!(
            statistics.metadata.helper.as_ref().unwrap().kind,
            HelperKind::Statistics
        );
    }
}
