use super::client::Gen1Client;
use crate::domain::{CapabilityKind, CapabilityValue};
use anyhow::{Context, Result};

pub(super) async fn execute(
    client: &Gen1Client,
    component: &str,
    kind: &CapabilityKind,
    value: &CapabilityValue,
) -> Result<()> {
    let (component_type, id) = parse_component(component)?;
    let (path, query) = match (component_type, kind) {
        ("relay", CapabilityKind::Switch) => (
            format!("relay/{id}"),
            vec![(
                "turn".into(),
                on_off(value.boolean().context("relay value must be boolean")?),
            )],
        ),
        ("light", CapabilityKind::Switch) => (
            format!("light/{id}"),
            vec![(
                "turn".into(),
                on_off(value.boolean().context("light value must be boolean")?),
            )],
        ),
        ("light", CapabilityKind::Brightness) => (
            format!("light/{id}"),
            vec![("brightness".into(), percentage(value, "brightness")?)],
        ),
        ("light", CapabilityKind::ColorTemperature) => (
            format!("light/{id}"),
            vec![(
                "temp".into(),
                value
                    .number()
                    .context("colour temperature must be numeric")?
                    .round()
                    .to_string(),
            )],
        ),
        ("roller", CapabilityKind::CoverPosition) => (
            format!("roller/{id}"),
            vec![
                ("go".into(), "to_pos".into()),
                ("roller_pos".into(), percentage(value, "cover position")?),
            ],
        ),
        ("roller", CapabilityKind::CoverState) => {
            let CapabilityValue::Text(action) = value else {
                anyhow::bail!("cover action must be text");
            };
            anyhow::ensure!(
                matches!(action.as_str(), "open" | "close" | "stop"),
                "unsupported cover action"
            );
            (format!("roller/{id}"), vec![("go".into(), action.clone())])
        }
        _ => anyhow::bail!("unsupported Shelly Gen1 component command"),
    };
    client.request(&path, &query).await?;
    Ok(())
}

fn parse_component(component: &str) -> Result<(&str, u8)> {
    let (kind, id) = component
        .split_once(':')
        .context("Shelly component has no id")?;
    Ok((kind, id.parse().context("invalid Shelly component id")?))
}

fn on_off(value: bool) -> String {
    if value { "on" } else { "off" }.into()
}

fn percentage(value: &CapabilityValue, name: &str) -> Result<String> {
    Ok(value
        .number()
        .with_context(|| format!("{name} must be numeric"))?
        .clamp(0.0, 100.0)
        .round()
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gen1_output_addresses() {
        assert_eq!(parse_component("relay:1").expect("relay"), ("relay", 1));
        assert!(parse_component("relay").is_err());
    }

    #[test]
    fn percentages_are_bounded_for_device_commands() {
        assert_eq!(
            percentage(&CapabilityValue::Number(120.0), "brightness").expect("value"),
            "100"
        );
    }
}
