use super::{ServiceClient, xml};
use anyhow::Result;
use reqwest::Url;

const IMAGING_NAMESPACE: &str = "http://www.onvif.org/ver20/imaging/wsdl";
const SCHEMA_NAMESPACE: &str = "http://www.onvif.org/ver10/schema";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloatRange {
    pub min: f32,
    pub max: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IrCutFilterMode {
    Auto,
    On,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoFocusMode {
    Auto,
    Manual,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImagingSettings {
    pub brightness: Option<f32>,
    pub color_saturation: Option<f32>,
    pub contrast: Option<f32>,
    pub sharpness: Option<f32>,
    pub ir_cut_filter: Option<IrCutFilterMode>,
    pub autofocus: Option<AutoFocusMode>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImagingOptions {
    pub brightness: Option<FloatRange>,
    pub color_saturation: Option<FloatRange>,
    pub contrast: Option<FloatRange>,
    pub sharpness: Option<FloatRange>,
    pub ir_cut_filter: Vec<IrCutFilterMode>,
    pub autofocus: Vec<AutoFocusMode>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImagingSnapshot {
    pub settings: ImagingSettings,
    pub options: ImagingOptions,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImagingSetting {
    Brightness(f32),
    ColorSaturation(f32),
    Contrast(f32),
    Sharpness(f32),
    IrCutFilter(IrCutFilterMode),
    Autofocus(AutoFocusMode),
}

pub async fn snapshot(
    client: &ServiceClient,
    endpoint: &Url,
    source_token: &str,
) -> Result<ImagingSnapshot> {
    validate_token(source_token)?;
    let (settings, options) = tokio::try_join!(
        get_settings(client, endpoint, source_token),
        get_options(client, endpoint, source_token)
    )?;
    Ok(ImagingSnapshot { settings, options })
}

pub async fn set(
    client: &ServiceClient,
    endpoint: &Url,
    source_token: &str,
    setting: ImagingSetting,
) -> Result<()> {
    validate_token(source_token)?;
    let token = quick_xml::escape::escape(source_token);
    let setting = setting_xml(setting)?;
    let body = format!(
        "<timg:SetImagingSettings xmlns:timg=\"{IMAGING_NAMESPACE}\"><timg:VideoSourceToken>{token}</timg:VideoSourceToken><timg:ImagingSettings>{setting}</timg:ImagingSettings><timg:ForcePersistence>true</timg:ForcePersistence></timg:SetImagingSettings>"
    );
    client
        .action(
            endpoint,
            &format!("{IMAGING_NAMESPACE}/SetImagingSettings"),
            &body,
        )
        .await?;
    Ok(())
}

async fn get_settings(
    client: &ServiceClient,
    endpoint: &Url,
    source_token: &str,
) -> Result<ImagingSettings> {
    let response = request(client, endpoint, "GetImagingSettings", source_token).await?;
    parse_settings(&response)
}

async fn get_options(
    client: &ServiceClient,
    endpoint: &Url,
    source_token: &str,
) -> Result<ImagingOptions> {
    let response = request(client, endpoint, "GetOptions", source_token).await?;
    parse_options(&response)
}

async fn request(
    client: &ServiceClient,
    endpoint: &Url,
    action: &str,
    source_token: &str,
) -> Result<String> {
    let token = quick_xml::escape::escape(source_token);
    client
        .action(
            endpoint,
            &format!("{IMAGING_NAMESPACE}/{action}"),
            &format!(
                "<timg:{action} xmlns:timg=\"{IMAGING_NAMESPACE}\"><timg:VideoSourceToken>{token}</timg:VideoSourceToken></timg:{action}>"
            ),
        )
        .await
}

fn parse_settings(payload: &str) -> Result<ImagingSettings> {
    let values = xml::elements(payload, 2 * 1024 * 1024)?;
    Ok(ImagingSettings {
        brightness: number(&values, "Brightness"),
        color_saturation: number(&values, "ColorSaturation"),
        contrast: number(&values, "Contrast"),
        sharpness: number(&values, "Sharpness"),
        ir_cut_filter: xml::first_text(&values, "IrCutFilter").and_then(parse_ir_mode),
        autofocus: xml::first_text(&values, "AutoFocusMode").and_then(parse_focus_mode),
    })
}

fn parse_options(payload: &str) -> Result<ImagingOptions> {
    let values = xml::elements(payload, 2 * 1024 * 1024)?;
    Ok(ImagingOptions {
        brightness: range(&values, "Brightness"),
        color_saturation: range(&values, "ColorSaturation"),
        contrast: range(&values, "Contrast"),
        sharpness: range(&values, "Sharpness"),
        ir_cut_filter: unique_modes(
            values
                .iter()
                .filter(|value| {
                    value
                        .path
                        .last()
                        .is_some_and(|name| name == "IrCutFilterModes")
                })
                .filter_map(|value| parse_ir_mode(&value.text)),
        ),
        autofocus: unique_modes(
            values
                .iter()
                .filter(|value| {
                    value
                        .path
                        .last()
                        .is_some_and(|name| name == "AutoFocusModes")
                })
                .filter_map(|value| parse_focus_mode(&value.text)),
        ),
    })
}

fn number(values: &[xml::ElementValue], name: &str) -> Option<f32> {
    xml::first_text(values, name)
        .and_then(|value| value.parse::<f32>().ok())
        .filter(|value| value.is_finite())
}

fn range(values: &[xml::ElementValue], name: &str) -> Option<FloatRange> {
    let child = |child: &str| {
        values.iter().find_map(|value| {
            value
                .path
                .ends_with(&[name.to_owned(), child.to_owned()])
                .then(|| value.text.parse::<f32>().ok())
                .flatten()
                .filter(|value| value.is_finite())
        })
    };
    let range = FloatRange {
        min: child("Min")?,
        max: child("Max")?,
    };
    (range.min <= range.max).then_some(range)
}

fn unique_modes<T: Copy + PartialEq>(modes: impl Iterator<Item = T>) -> Vec<T> {
    let mut output = Vec::new();
    for mode in modes.take(16) {
        if !output.contains(&mode) {
            output.push(mode);
        }
    }
    output
}

fn setting_xml(setting: ImagingSetting) -> Result<String> {
    let number = |name: &str, value: f32| -> Result<String> {
        anyhow::ensure!(value.is_finite(), "ONVIF imaging value must be finite");
        Ok(format!(
            "<tt:{name} xmlns:tt=\"{SCHEMA_NAMESPACE}\">{value}</tt:{name}>"
        ))
    };
    match setting {
        ImagingSetting::Brightness(value) => number("Brightness", value),
        ImagingSetting::ColorSaturation(value) => number("ColorSaturation", value),
        ImagingSetting::Contrast(value) => number("Contrast", value),
        ImagingSetting::Sharpness(value) => number("Sharpness", value),
        ImagingSetting::IrCutFilter(mode) => Ok(format!(
            "<tt:IrCutFilter xmlns:tt=\"{SCHEMA_NAMESPACE}\">{}</tt:IrCutFilter>",
            ir_mode(mode)
        )),
        ImagingSetting::Autofocus(mode) => Ok(format!(
            "<tt:Focus xmlns:tt=\"{SCHEMA_NAMESPACE}\"><tt:AutoFocusMode>{}</tt:AutoFocusMode></tt:Focus>",
            focus_mode(mode)
        )),
    }
}

fn validate_token(token: &str) -> Result<()> {
    anyhow::ensure!(
        !token.trim().is_empty() && token.len() <= 256 && !token.contains(['\0', '\r', '\n']),
        "invalid ONVIF video source token"
    );
    Ok(())
}

fn parse_ir_mode(value: &str) -> Option<IrCutFilterMode> {
    match value.trim().to_ascii_uppercase().as_str() {
        "AUTO" => Some(IrCutFilterMode::Auto),
        "ON" => Some(IrCutFilterMode::On),
        "OFF" => Some(IrCutFilterMode::Off),
        _ => None,
    }
}

fn parse_focus_mode(value: &str) -> Option<AutoFocusMode> {
    match value.trim().to_ascii_uppercase().as_str() {
        "AUTO" => Some(AutoFocusMode::Auto),
        "MANUAL" => Some(AutoFocusMode::Manual),
        _ => None,
    }
}

fn ir_mode(mode: IrCutFilterMode) -> &'static str {
    match mode {
        IrCutFilterMode::Auto => "AUTO",
        IrCutFilterMode::On => "ON",
        IrCutFilterMode::Off => "OFF",
    }
}

fn focus_mode(mode: AutoFocusMode) -> &'static str {
    match mode {
        AutoFocusMode::Auto => "AUTO",
        AutoFocusMode::Manual => "MANUAL",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_settings_and_device_specific_ranges() {
        let settings = parse_settings(r#"<Envelope><Body><GetImagingSettingsResponse><ImagingSettings><Brightness>42.5</Brightness><ColorSaturation>55</ColorSaturation><Contrast>60</Contrast><Sharpness>7</Sharpness><IrCutFilter>AUTO</IrCutFilter><Focus><AutoFocusMode>MANUAL</AutoFocusMode></Focus></ImagingSettings></GetImagingSettingsResponse></Body></Envelope>"#).expect("settings");
        assert_eq!(settings.brightness, Some(42.5));
        assert_eq!(settings.ir_cut_filter, Some(IrCutFilterMode::Auto));
        assert_eq!(settings.autofocus, Some(AutoFocusMode::Manual));

        let options = parse_options(r#"<Envelope><Body><GetOptionsResponse><ImagingOptions><Brightness><Min>0</Min><Max>100</Max></Brightness><Contrast><Min>1</Min><Max>10</Max></Contrast><IrCutFilterModes>ON</IrCutFilterModes><IrCutFilterModes>OFF</IrCutFilterModes><IrCutFilterModes>AUTO</IrCutFilterModes><Focus><AutoFocusModes>AUTO</AutoFocusModes><AutoFocusModes>MANUAL</AutoFocusModes></Focus></ImagingOptions></GetOptionsResponse></Body></Envelope>"#).expect("options");
        assert_eq!(
            options.brightness,
            Some(FloatRange {
                min: 0.0,
                max: 100.0
            })
        );
        assert_eq!(
            options.contrast,
            Some(FloatRange {
                min: 1.0,
                max: 10.0
            })
        );
        assert_eq!(options.ir_cut_filter.len(), 3);
        assert_eq!(options.autofocus.len(), 2);
    }

    #[test]
    fn authors_only_the_selected_persistent_setting() {
        let body = setting_xml(ImagingSetting::Autofocus(AutoFocusMode::Auto)).expect("body");
        assert!(body.contains("<tt:AutoFocusMode>AUTO</tt:AutoFocusMode>"));
        assert!(!body.contains("Brightness"));
        assert!(setting_xml(ImagingSetting::Brightness(f32::NAN)).is_err());
    }
}
