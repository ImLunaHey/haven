use anyhow::{Context, Result};
use quick_xml::{
    Reader,
    encoding::Decoder,
    events::{BytesRef, BytesStart, Event},
};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ElementValue {
    pub path: Vec<String>,
    pub attributes: HashMap<String, String>,
    pub text: String,
}

#[derive(Debug)]
struct Frame {
    name: String,
    attributes: HashMap<String, String>,
    text: String,
}

pub(super) fn elements(xml: &str, maximum_bytes: usize) -> Result<Vec<ElementValue>> {
    anyhow::ensure!(
        xml.len() <= maximum_bytes,
        "ONVIF XML exceeds its response limit"
    );
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    let mut stack = Vec::<Frame>::new();
    let mut output = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) => stack.push(frame(&start, reader.decoder())?),
            Ok(Event::Empty(start)) => {
                let frame = frame(&start, reader.decoder())?;
                let mut path = stack
                    .iter()
                    .map(|item| item.name.clone())
                    .collect::<Vec<_>>();
                path.push(frame.name);
                output.push(ElementValue {
                    path,
                    attributes: frame.attributes,
                    text: String::new(),
                });
            }
            Ok(Event::Text(text)) => {
                if let Some(frame) = stack.last_mut() {
                    frame
                        .text
                        .push_str(&quick_xml::escape::unescape(&text.decode()?)?);
                }
            }
            Ok(Event::CData(text)) => {
                if let Some(frame) = stack.last_mut() {
                    frame.text.push_str(&text.decode()?);
                }
            }
            Ok(Event::GeneralRef(reference)) => {
                if let Some(frame) = stack.last_mut() {
                    frame.text.push_str(&reference_text(&reference)?);
                }
            }
            Ok(Event::End(_)) => {
                let frame = stack
                    .pop()
                    .context("ONVIF XML closed an element that was not open")?;
                let mut path = stack
                    .iter()
                    .map(|item| item.name.clone())
                    .collect::<Vec<_>>();
                path.push(frame.name);
                output.push(ElementValue {
                    path,
                    attributes: frame.attributes,
                    text: frame.text.trim().to_owned(),
                });
            }
            Ok(Event::DocType(_)) => anyhow::bail!("ONVIF XML cannot contain a doctype"),
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(error).context("invalid ONVIF XML"),
        }
    }
    anyhow::ensure!(stack.is_empty(), "ONVIF XML contains unclosed elements");
    Ok(output)
}

pub(super) fn reference_text(reference: &BytesRef<'_>) -> Result<String> {
    if let Some(character) = reference.resolve_char_ref()? {
        return Ok(character.to_string());
    }
    let name = reference.decode()?;
    let value = match name.as_ref() {
        "amp" => "&",
        "apos" => "'",
        "gt" => ">",
        "lt" => "<",
        "quot" => "\"",
        _ => anyhow::bail!("ONVIF XML contains an unsupported entity reference"),
    };
    Ok(value.to_owned())
}

pub(super) fn first_text<'a>(elements: &'a [ElementValue], name: &str) -> Option<&'a str> {
    elements
        .iter()
        .find(|element| {
            element
                .path
                .last()
                .is_some_and(|candidate| candidate == name)
                && !element.text.is_empty()
        })
        .map(|element| element.text.as_str())
}

fn frame(start: &BytesStart<'_>, decoder: Decoder) -> Result<Frame> {
    let name = String::from_utf8_lossy(start.local_name().as_ref()).into_owned();
    let attributes = start
        .attributes()
        .with_checks(false)
        .map(|attribute| {
            let attribute = attribute?;
            let name = String::from_utf8_lossy(attribute.key.local_name().as_ref()).into_owned();
            let value = attribute.decode_and_unescape_value(decoder)?.into_owned();
            Ok((name, value))
        })
        .collect::<Result<HashMap<_, _>, quick_xml::Error>>()?;
    Ok(Frame {
        name,
        attributes,
        text: String::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_namespace_independent_paths_attributes_and_text() {
        let values = elements(r#"<s:Envelope xmlns:s="urn:s"><s:Body><trt:Profiles xmlns:trt="urn:m" token="main"><trt:Name>Main &amp; clear</trt:Name></trt:Profiles></s:Body></s:Envelope>"#, 1024).expect("XML");
        let profile = values
            .iter()
            .find(|value| value.path.last().is_some_and(|name| name == "Profiles"))
            .expect("profile");
        assert_eq!(
            profile.attributes.get("token").map(String::as_str),
            Some("main")
        );
        assert_eq!(first_text(&values, "Name"), Some("Main & clear"));
        assert!(values.iter().any(|value| value.path.ends_with(&[
            "Body".into(),
            "Profiles".into(),
            "Name".into()
        ])));
    }

    #[test]
    fn resolves_character_references_and_rejects_custom_entities() {
        assert_eq!(
            first_text(
                &elements("<Name>Cam &#x31;</Name>", 128).expect("XML"),
                "Name"
            ),
            Some("Cam 1")
        );
        assert!(elements("<Name>&camera;</Name>", 128).is_err());
    }
}
