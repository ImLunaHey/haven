use std::collections::HashMap;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

const REQUESTED_ATTRIBUTES: &[&str] = &[
    "printer-name",
    "printer-make-and-model",
    "printer-state",
    "printer-state-reasons",
    "printer-is-accepting-jobs",
    "queued-job-count",
    "printer-up-time",
    "marker-names",
    "marker-levels",
    "marker-high-levels",
    "marker-low-levels",
    "marker-colors",
    "marker-types",
];

#[derive(Debug, Clone, PartialEq)]
enum IppValue {
    Integer(i32),
    Boolean(bool),
    Text(String),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IppAttributes(HashMap<String, Vec<IppValue>>);

pub fn request(printer_uri: &str) -> Vec<u8> {
    let mut output = vec![0x02, 0x00, 0x00, 0x0b, 0x00, 0x00, 0x00, 0x01, 0x01];
    write_attribute(&mut output, 0x47, "attributes-charset", b"utf-8");
    write_attribute(&mut output, 0x48, "attributes-natural-language", b"en-gb");
    write_attribute(&mut output, 0x45, "printer-uri", printer_uri.as_bytes());
    for (index, attribute) in REQUESTED_ATTRIBUTES.iter().enumerate() {
        write_attribute(
            &mut output,
            0x44,
            if index == 0 {
                "requested-attributes"
            } else {
                ""
            },
            attribute.as_bytes(),
        );
    }
    output.push(0x03);
    output
}

fn write_attribute(output: &mut Vec<u8>, tag: u8, name: &str, value: &[u8]) {
    output.push(tag);
    output.extend_from_slice(&(name.len() as u16).to_be_bytes());
    output.extend_from_slice(name.as_bytes());
    output.extend_from_slice(&(value.len() as u16).to_be_bytes());
    output.extend_from_slice(value);
}

pub fn parse(body: &[u8]) -> anyhow::Result<IppAttributes> {
    anyhow::ensure!(body.len() >= 9, "IPP response is truncated");
    let status = u16::from_be_bytes([body[2], body[3]]);
    anyhow::ensure!(
        status <= 0x00ff,
        "printer returned IPP status {status:#06x}"
    );
    let mut offset = 8usize;
    let mut current_name = String::new();
    let mut attributes = HashMap::<String, Vec<IppValue>>::new();
    let mut count = 0usize;
    while let Some(&tag) = body.get(offset) {
        offset += 1;
        if tag == 0x03 {
            break;
        }
        if tag <= 0x0f {
            current_name.clear();
            continue;
        }
        count += 1;
        anyhow::ensure!(count <= 512, "IPP response has too many attributes");
        let name_length = take_u16(body, &mut offset)? as usize;
        let name = take(body, &mut offset, name_length)?;
        if name_length > 0 {
            current_name = std::str::from_utf8(name)
                .map_err(|_| anyhow::anyhow!("IPP attribute name is not UTF-8"))?
                .trim()
                .to_owned();
        }
        anyhow::ensure!(
            !current_name.is_empty() && current_name.len() <= 128,
            "IPP attribute name is invalid"
        );
        let value_length = take_u16(body, &mut offset)? as usize;
        anyhow::ensure!(value_length <= 65_536, "IPP attribute value is too large");
        let value = take(body, &mut offset, value_length)?;
        if let Some(value) = decode_value(tag, value) {
            attributes
                .entry(current_name.clone())
                .or_default()
                .push(value);
        }
    }
    Ok(IppAttributes(attributes))
}

fn take_u16(body: &[u8], offset: &mut usize) -> anyhow::Result<u16> {
    let bytes = take(body, offset, 2)?;
    Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn take<'a>(body: &'a [u8], offset: &mut usize, length: usize) -> anyhow::Result<&'a [u8]> {
    let end = offset
        .checked_add(length)
        .ok_or_else(|| anyhow::anyhow!("IPP response offset overflow"))?;
    let value = body
        .get(*offset..end)
        .ok_or_else(|| anyhow::anyhow!("IPP response is truncated"))?;
    *offset = end;
    Ok(value)
}

fn decode_value(tag: u8, value: &[u8]) -> Option<IppValue> {
    match tag {
        0x21 | 0x23 if value.len() == 4 => Some(IppValue::Integer(i32::from_be_bytes(
            value.try_into().ok()?,
        ))),
        0x22 if value.len() == 1 => Some(IppValue::Boolean(value[0] != 0)),
        0x41..=0x49 => std::str::from_utf8(value)
            .ok()
            .map(str::trim)
            .filter(|value| !value.is_empty() && value.len() <= 4_096)
            .map(|value| IppValue::Text(value.to_owned())),
        _ => None,
    }
}

pub fn observations(attributes: &IppAttributes) -> Vec<ObservedCapability> {
    let state = attributes.integer("printer-state").map(printer_state);
    let reasons = attributes.texts("printer-state-reasons");
    let mut output = vec![boolean("Connected", CapabilityKind::Connectivity, true)];
    if let Some(state) = state {
        output.push(text(
            "Printer state",
            CapabilityKind::Enumeration,
            state,
            vec!["idle".into(), "processing".into(), "stopped".into()],
        ));
    }
    if let Some(value) = attributes.boolean("printer-is-accepting-jobs") {
        output.push(boolean(
            "Accepting jobs",
            CapabilityKind::GenericBoolean,
            value,
        ));
    }
    if let Some(value) = attributes.integer("queued-job-count") {
        output.push(number(
            "Queued jobs",
            CapabilityKind::Count,
            f64::from(value.max(0)),
            None,
        ));
    }
    if let Some(value) = attributes.integer("printer-up-time") {
        output.push(number(
            "Printer uptime",
            CapabilityKind::Uptime,
            f64::from(value.max(0)),
            Some("s"),
        ));
    }
    if !reasons.is_empty() {
        output.push(text(
            "Printer notices",
            CapabilityKind::Text,
            &reasons.join(", ").replace('-', " "),
            vec![],
        ));
    }
    let has_problem = state == Some("stopped")
        || reasons
            .iter()
            .any(|reason| !matches!(reason.as_str(), "none" | "none-report"));
    output.push(boolean(
        "Needs attention",
        CapabilityKind::Problem,
        has_problem,
    ));
    output.extend(marker_observations(attributes));
    output
}

fn marker_observations(attributes: &IppAttributes) -> Vec<ObservedCapability> {
    let names = attributes.texts("marker-names");
    let levels = attributes.integers("marker-levels");
    let colors = attributes.texts("marker-colors");
    let types = attributes.texts("marker-types");
    levels
        .into_iter()
        .enumerate()
        .filter(|(_, level)| *level >= 0)
        .map(|(index, level)| {
            let name = names
                .get(index)
                .cloned()
                .or_else(|| colors.get(index).cloned())
                .or_else(|| types.get(index).cloned())
                .unwrap_or_else(|| format!("Supply {}", index + 1));
            number(
                &format!("{} level", name.replace('-', " ")),
                CapabilityKind::Count,
                f64::from(level.clamp(0, 100)),
                Some("%"),
            )
        })
        .collect()
}

fn printer_state(value: i32) -> &'static str {
    match value {
        3 => "idle",
        4 => "processing",
        5 => "stopped",
        _ => "unknown",
    }
}

impl IppAttributes {
    fn integer(&self, name: &str) -> Option<i32> {
        self.integers(name).into_iter().next()
    }

    fn integers(&self, name: &str) -> Vec<i32> {
        self.0
            .get(name)
            .into_iter()
            .flatten()
            .filter_map(|value| match value {
                IppValue::Integer(value) => Some(*value),
                _ => None,
            })
            .collect()
    }

    fn boolean(&self, name: &str) -> Option<bool> {
        self.0.get(name)?.iter().find_map(|value| match value {
            IppValue::Boolean(value) => Some(*value),
            _ => None,
        })
    }

    fn texts(&self, name: &str) -> Vec<String> {
        self.0
            .get(name)
            .into_iter()
            .flatten()
            .filter_map(|value| match value {
                IppValue::Text(value) => Some(value.clone()),
                _ => None,
            })
            .collect()
    }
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

fn number(name: &str, kind: CapabilityKind, value: f64, unit: Option<&str>) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Number(value),
        unit: unit.map(str::to_owned),
        writable: false,
        options: vec![],
    }
}

fn text(name: &str, kind: CapabilityKind, value: &str, options: Vec<String>) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value: CapabilityValue::Text(value.into()),
        unit: None,
        writable: false,
        options,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn append(output: &mut Vec<u8>, tag: u8, name: &str, value: &[u8]) {
        write_attribute(output, tag, name, value);
    }

    fn response() -> Vec<u8> {
        let mut output = vec![0x02, 0x00, 0x00, 0x00, 0, 0, 0, 1, 0x04];
        append(&mut output, 0x23, "printer-state", &4i32.to_be_bytes());
        append(&mut output, 0x44, "printer-state-reasons", b"toner-low");
        append(&mut output, 0x22, "printer-is-accepting-jobs", &[1]);
        append(&mut output, 0x21, "queued-job-count", &2i32.to_be_bytes());
        append(&mut output, 0x21, "printer-up-time", &600i32.to_be_bytes());
        append(&mut output, 0x42, "marker-names", b"Black toner");
        append(&mut output, 0x42, "", b"Cyan toner");
        append(&mut output, 0x21, "marker-levels", &76i32.to_be_bytes());
        append(&mut output, 0x21, "", &42i32.to_be_bytes());
        output.push(0x03);
        output
    }

    #[test]
    fn request_is_a_bounded_get_printer_attributes_operation() {
        let request = request("ipp://10.0.0.20:631/ipp/print");
        assert_eq!(&request[..4], &[0x02, 0x00, 0x00, 0x0b]);
        assert_eq!(request.last(), Some(&0x03));
        assert!(request.windows(13).any(|part| part == b"marker-levels"));
    }

    #[test]
    fn parses_state_jobs_uptime_reasons_and_supply_levels() {
        let attributes = parse(&response()).expect("valid IPP response");
        let observations = observations(&attributes);
        assert!(observations.iter().any(|item| {
            item.kind == CapabilityKind::Enumeration
                && item.value == CapabilityValue::Text("processing".into())
        }));
        assert!(observations.iter().any(|item| {
            item.name.as_deref() == Some("Black toner level")
                && item.value == CapabilityValue::Number(76.0)
        }));
        assert!(observations.iter().any(|item| {
            item.kind == CapabilityKind::Problem && item.value == CapabilityValue::Boolean(true)
        }));
    }

    #[test]
    fn rejects_failed_and_truncated_responses() {
        let mut failed = response();
        failed[2..4].copy_from_slice(&0x0500u16.to_be_bytes());
        assert!(parse(&failed).is_err());
        assert!(parse(&response()[..12]).is_err());
    }
}
