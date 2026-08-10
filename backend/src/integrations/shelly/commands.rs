use super::ShellyClient;
use crate::domain::{CapabilityKind, CapabilityValue};
use anyhow::{Context, Result};

pub(super) async fn execute(
    client: &ShellyClient,
    component: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let (component_type, id) = parse_component(component)?;
    let (method, params) = match (component_type, kind) {
        ("switch", CapabilityKind::Switch) => (
            "Switch.Set",
            serde_json::json!({"id": id, "on": value.boolean().context("switch value must be boolean")?, "tag": "haven"}),
        ),
        ("light", CapabilityKind::Switch) => (
            "Light.Set",
            serde_json::json!({"id": id, "on": value.boolean().context("light value must be boolean")?}),
        ),
        ("light", CapabilityKind::Brightness) => (
            "Light.Set",
            serde_json::json!({"id": id, "brightness": value.number().context("brightness must be numeric")?.clamp(0.0, 100.0)}),
        ),
        ("light", CapabilityKind::ColorTemperature) => (
            "Light.Set",
            serde_json::json!({"id": id, "temp": value.number().context("colour temperature must be numeric")?}),
        ),
        ("cover", CapabilityKind::CoverPosition) => (
            "Cover.GoToPosition",
            serde_json::json!({"id": id, "pos": value.number().context("cover position must be numeric")?.clamp(0.0, 100.0)}),
        ),
        _ => anyhow::bail!("unsupported Shelly component command"),
    };
    client.call(method, params).await?;
    Ok(())
}

fn parse_component(component: &str) -> Result<(&str, u8)> {
    let (kind, id) = component
        .split_once(':')
        .context("Shelly component has no id")?;
    Ok((kind, id.parse().context("invalid Shelly component id")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_component_instance() {
        assert_eq!(
            parse_component("switch:1").expect("component"),
            ("switch", 1)
        );
        assert!(parse_component("switch").is_err());
    }
}
