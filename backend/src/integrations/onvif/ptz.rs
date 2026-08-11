use super::{ServiceClient, xml};
use anyhow::{Context, Result};
use quick_xml::{
    Reader,
    encoding::Decoder,
    escape::escape,
    events::{BytesStart, Event},
};
use reqwest::Url;

const PTZ_NAMESPACE: &str = "http://www.onvif.org/ver20/ptz/wsdl";
const SCHEMA_NAMESPACE: &str = "http://www.onvif.org/ver10/schema";

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PtzVector {
    pub pan: Option<f32>,
    pub tilt: Option<f32>,
    pub zoom: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PtzCommand {
    Continuous {
        velocity: PtzVector,
        duration_ms: u32,
    },
    Relative {
        translation: PtzVector,
        speed: Option<PtzVector>,
    },
    Absolute {
        position: PtzVector,
        speed: Option<PtzVector>,
    },
    GotoPreset {
        token: String,
        speed: Option<PtzVector>,
    },
    Stop {
        pan_tilt: bool,
        zoom: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PtzPreset {
    pub token: String,
    pub name: String,
}

pub async fn command(
    client: &ServiceClient,
    endpoint: &Url,
    profile_token: &str,
    command: &PtzCommand,
) -> Result<()> {
    validate_token(profile_token, "profile")?;
    let (action, body) = command_body(profile_token, command)?;
    client
        .action(endpoint, &format!("{PTZ_NAMESPACE}/{action}"), &body)
        .await?;
    Ok(())
}

pub async fn presets(
    client: &ServiceClient,
    endpoint: &Url,
    profile_token: &str,
) -> Result<Vec<PtzPreset>> {
    validate_token(profile_token, "profile")?;
    let token = escape(profile_token);
    let response = client
        .action(
            endpoint,
            &format!("{PTZ_NAMESPACE}/GetPresets"),
            &format!(
                "<tptz:GetPresets xmlns:tptz=\"{PTZ_NAMESPACE}\"><tptz:ProfileToken>{token}</tptz:ProfileToken></tptz:GetPresets>"
            ),
        )
        .await?;
    parse_presets(&response)
}

fn command_body(profile_token: &str, command: &PtzCommand) -> Result<(&'static str, String)> {
    let token = escape(profile_token);
    match command {
        PtzCommand::Continuous {
            velocity,
            duration_ms,
        } => {
            validate_vector(velocity, true)?;
            anyhow::ensure!(
                (100..=60_000).contains(duration_ms),
                "ONVIF continuous move duration must be between 100 and 60000ms"
            );
            Ok((
                "ContinuousMove",
                format!(
                    "<tptz:ContinuousMove xmlns:tptz=\"{PTZ_NAMESPACE}\"><tptz:ProfileToken>{token}</tptz:ProfileToken><tptz:Velocity>{}</tptz:Velocity><tptz:Timeout>PT{:.3}S</tptz:Timeout></tptz:ContinuousMove>",
                    vector_xml(velocity),
                    *duration_ms as f32 / 1_000.0
                ),
            ))
        }
        PtzCommand::Relative { translation, speed } => {
            validate_vector(translation, true)?;
            validate_optional_speed(speed)?;
            Ok((
                "RelativeMove",
                format!(
                    "<tptz:RelativeMove xmlns:tptz=\"{PTZ_NAMESPACE}\"><tptz:ProfileToken>{token}</tptz:ProfileToken><tptz:Translation>{}</tptz:Translation>{}</tptz:RelativeMove>",
                    vector_xml(translation),
                    optional_speed_xml(speed)
                ),
            ))
        }
        PtzCommand::Absolute { position, speed } => {
            validate_vector(position, true)?;
            validate_optional_speed(speed)?;
            Ok((
                "AbsoluteMove",
                format!(
                    "<tptz:AbsoluteMove xmlns:tptz=\"{PTZ_NAMESPACE}\"><tptz:ProfileToken>{token}</tptz:ProfileToken><tptz:Position>{}</tptz:Position>{}</tptz:AbsoluteMove>",
                    vector_xml(position),
                    optional_speed_xml(speed)
                ),
            ))
        }
        PtzCommand::GotoPreset {
            token: preset,
            speed,
        } => {
            validate_token(preset, "preset")?;
            validate_optional_speed(speed)?;
            Ok((
                "GotoPreset",
                format!(
                    "<tptz:GotoPreset xmlns:tptz=\"{PTZ_NAMESPACE}\"><tptz:ProfileToken>{token}</tptz:ProfileToken><tptz:PresetToken>{}</tptz:PresetToken>{}</tptz:GotoPreset>",
                    escape(preset),
                    optional_speed_xml(speed)
                ),
            ))
        }
        PtzCommand::Stop { pan_tilt, zoom } => {
            anyhow::ensure!(*pan_tilt || *zoom, "ONVIF stop must select an axis");
            Ok((
                "Stop",
                format!(
                    "<tptz:Stop xmlns:tptz=\"{PTZ_NAMESPACE}\"><tptz:ProfileToken>{token}</tptz:ProfileToken><tptz:PanTilt>{pan_tilt}</tptz:PanTilt><tptz:Zoom>{zoom}</tptz:Zoom></tptz:Stop>"
                ),
            ))
        }
    }
}

fn validate_token(token: &str, kind: &str) -> Result<()> {
    anyhow::ensure!(
        !token.trim().is_empty() && token.len() <= 256 && !token.contains(['\0', '\r', '\n']),
        "invalid ONVIF {kind} token"
    );
    Ok(())
}

fn validate_optional_speed(speed: &Option<PtzVector>) -> Result<()> {
    if let Some(speed) = speed {
        validate_vector(speed, true)?;
    }
    Ok(())
}

fn validate_vector(vector: &PtzVector, require_axis: bool) -> Result<()> {
    anyhow::ensure!(
        vector.pan.is_some() == vector.tilt.is_some(),
        "ONVIF pan and tilt must be provided together"
    );
    anyhow::ensure!(
        !require_axis || vector.pan.is_some() || vector.zoom.is_some(),
        "ONVIF PTZ vector must select an axis"
    );
    for value in [vector.pan, vector.tilt, vector.zoom].into_iter().flatten() {
        anyhow::ensure!(
            value.is_finite() && (-1.0..=1.0).contains(&value),
            "ONVIF PTZ values must be finite and between -1 and 1"
        );
    }
    Ok(())
}

fn vector_xml(vector: &PtzVector) -> String {
    let pan_tilt = match (vector.pan, vector.tilt) {
        (Some(pan), Some(tilt)) => {
            format!("<tt:PanTilt xmlns:tt=\"{SCHEMA_NAMESPACE}\" x=\"{pan}\" y=\"{tilt}\" />")
        }
        _ => String::new(),
    };
    let zoom = vector.zoom.map_or_else(String::new, |zoom| {
        format!("<tt:Zoom xmlns:tt=\"{SCHEMA_NAMESPACE}\" x=\"{zoom}\" />")
    });
    format!("{pan_tilt}{zoom}")
}

fn optional_speed_xml(speed: &Option<PtzVector>) -> String {
    speed
        .as_ref()
        .map(|speed| format!("<tptz:Speed>{}</tptz:Speed>", vector_xml(speed)))
        .unwrap_or_default()
}

fn parse_presets(payload: &str) -> Result<Vec<PtzPreset>> {
    anyhow::ensure!(
        payload.len() <= 2 * 1024 * 1024,
        "ONVIF preset response is too large"
    );
    let mut reader = Reader::from_str(payload);
    reader.config_mut().trim_text(false);
    let mut presets = Vec::new();
    let mut current = None::<PtzPreset>;
    let mut in_name = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) => {
                let name = local_name(&start);
                if matches!(name.as_str(), "PTZPreset" | "Preset") {
                    current = attribute(&start, reader.decoder(), "token")?
                        .filter(|token| validate_token(token, "preset").is_ok())
                        .map(|token| PtzPreset {
                            token,
                            name: String::new(),
                        });
                } else if name == "Name" && current.is_some() {
                    in_name = true;
                }
            }
            Ok(Event::Text(text)) if in_name => {
                if let Some(preset) = current.as_mut() {
                    preset.name.push_str(&text.decode()?);
                }
            }
            Ok(Event::CData(text)) if in_name => {
                if let Some(preset) = current.as_mut() {
                    preset.name.push_str(&text.decode()?);
                }
            }
            Ok(Event::GeneralRef(reference)) if in_name => {
                if let Some(preset) = current.as_mut() {
                    preset.name.push_str(&xml::reference_text(&reference)?);
                }
            }
            Ok(Event::End(end)) => {
                let name = String::from_utf8_lossy(end.local_name().as_ref()).into_owned();
                if name == "Name" {
                    in_name = false;
                } else if matches!(name.as_str(), "PTZPreset" | "Preset") {
                    if let Some(mut preset) = current.take() {
                        preset.name = preset.name.trim().to_owned();
                        if preset.name.is_empty() {
                            preset.name = format!("Preset {}", presets.len() + 1);
                        }
                        presets.push(preset);
                        if presets.len() == 128 {
                            break;
                        }
                    }
                    in_name = false;
                }
            }
            Ok(Event::DocType(_)) => anyhow::bail!("ONVIF preset XML cannot contain a doctype"),
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(error).context("invalid ONVIF preset XML"),
        }
    }
    Ok(presets)
}

fn local_name(start: &BytesStart<'_>) -> String {
    String::from_utf8_lossy(start.local_name().as_ref()).into_owned()
}

fn attribute(start: &BytesStart<'_>, decoder: Decoder, name: &str) -> Result<Option<String>> {
    for attribute in start.attributes().with_checks(false) {
        let attribute = attribute?;
        if attribute.key.local_name().as_ref() == name.as_bytes() {
            return Ok(Some(
                attribute.decode_and_unescape_value(decoder)?.into_owned(),
            ));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authors_bounded_continuous_and_preset_commands() {
        let (action, body) = command_body(
            "main<&",
            &PtzCommand::Continuous {
                velocity: PtzVector {
                    pan: Some(-0.4),
                    tilt: Some(0.2),
                    zoom: None,
                },
                duration_ms: 750,
            },
        )
        .expect("command");
        assert_eq!(action, "ContinuousMove");
        assert!(body.contains("x=\"-0.4\" y=\"0.2\""));
        assert!(body.contains("PT0.750S"));
        assert!(body.contains("main&lt;&amp;"));

        assert!(
            command_body(
                "main",
                &PtzCommand::Stop {
                    pan_tilt: false,
                    zoom: false
                }
            )
            .is_err()
        );
        assert!(
            command_body(
                "main",
                &PtzCommand::Absolute {
                    position: PtzVector {
                        pan: Some(2.0),
                        tilt: Some(0.0),
                        zoom: None
                    },
                    speed: None
                }
            )
            .is_err()
        );
    }

    #[test]
    fn parses_named_presets_without_leaking_malformed_tokens() {
        let presets = parse_presets(r#"<Envelope><Body><GetPresetsResponse><Preset token="door"><Name>Front Door</Name><PTZPosition /></Preset><Preset token=""><Name>Broken</Name></Preset><Preset token="garden"><PTZPosition /></Preset></GetPresetsResponse></Body></Envelope>"#).expect("presets");
        assert_eq!(presets.len(), 2);
        assert_eq!(
            presets[0],
            PtzPreset {
                token: "door".into(),
                name: "Front Door".into()
            }
        );
        assert_eq!(presets[1].name, "Preset 2");
    }
}
