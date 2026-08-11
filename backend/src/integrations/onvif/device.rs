use super::{ServiceClient, xml};
use anyhow::{Context, Result};
use reqwest::Url;

const DEVICE_NAMESPACE: &str = "http://www.onvif.org/ver10/device/wsdl";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeviceInformation {
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub firmware_version: Option<String>,
    pub serial_number: Option<String>,
    pub hardware_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServiceEndpoints {
    pub media: Option<Url>,
    pub media2: Option<Url>,
    pub events: Option<Url>,
    pub ptz: Option<Url>,
    pub imaging: Option<Url>,
}

pub async fn information(
    client: &ServiceClient,
    device_service: &Url,
) -> Result<DeviceInformation> {
    let response = client
        .action(
            device_service,
            &format!("{DEVICE_NAMESPACE}/GetDeviceInformation"),
            &format!("<tds:GetDeviceInformation xmlns:tds=\"{DEVICE_NAMESPACE}\" />"),
        )
        .await?;
    parse_information(&response)
}

pub async fn capabilities(
    client: &ServiceClient,
    device_service: &Url,
) -> Result<ServiceEndpoints> {
    let response = client
        .action(
            device_service,
            &format!("{DEVICE_NAMESPACE}/GetCapabilities"),
            &format!("<tds:GetCapabilities xmlns:tds=\"{DEVICE_NAMESPACE}\"><tds:Category>All</tds:Category></tds:GetCapabilities>"),
        )
        .await?;
    parse_capabilities(client, &response)
}

fn parse_information(xml: &str) -> Result<DeviceInformation> {
    let values = xml::elements(xml, 2 * 1024 * 1024)?;
    let optional = |name| xml::first_text(&values, name).map(str::to_owned);
    Ok(DeviceInformation {
        manufacturer: optional("Manufacturer"),
        model: optional("Model"),
        firmware_version: optional("FirmwareVersion"),
        serial_number: optional("SerialNumber"),
        hardware_id: optional("HardwareId"),
    })
}

fn parse_capabilities(client: &ServiceClient, xml: &str) -> Result<ServiceEndpoints> {
    let values = xml::elements(xml, 2 * 1024 * 1024)?;
    let endpoint = |service: &str| -> Result<Option<Url>> {
        values
            .iter()
            .find(|value| {
                value.path.last().is_some_and(|name| name == "XAddr")
                    && value.path.iter().any(|name| name == service)
            })
            .map(|value| client.endpoint(&value.text))
            .transpose()
            .with_context(|| format!("invalid ONVIF {service} service address"))
    };
    Ok(ServiceEndpoints {
        media: endpoint("Media")?,
        media2: endpoint("Media2")?,
        events: endpoint("Events")?,
        ptz: endpoint("PTZ")?,
        imaging: endpoint("Imaging")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client() -> ServiceClient {
        ServiceClient::new(
            &Url::parse("http://10.0.0.20/onvif/device_service").expect("URL"),
            None,
            true,
            2,
        )
        .expect("client")
    }

    #[test]
    fn parses_identity_and_origin_locked_service_capabilities() {
        let info = parse_information("<Envelope><Body><GetDeviceInformationResponse><Manufacturer>Acme</Manufacturer><Model>Door Cam</Model><FirmwareVersion>1.2.3</FirmwareVersion><SerialNumber>ABC</SerialNumber><HardwareId>HW1</HardwareId></GetDeviceInformationResponse></Body></Envelope>").expect("info");
        assert_eq!(info.model.as_deref(), Some("Door Cam"));
        let capabilities = parse_capabilities(&client(), "<Envelope><Body><GetCapabilitiesResponse><Capabilities><Media><XAddr>http://10.0.0.20/onvif/media</XAddr></Media><Events><XAddr>http://10.0.0.20/onvif/events</XAddr></Events><PTZ><XAddr>http://10.0.0.20/onvif/ptz</XAddr></PTZ></Capabilities></GetCapabilitiesResponse></Body></Envelope>").expect("capabilities");
        assert_eq!(
            capabilities.media.as_ref().and_then(Url::host_str),
            Some("10.0.0.20")
        );
        assert!(capabilities.events.is_some());
        assert!(parse_capabilities(&client(), "<Capabilities><Media><XAddr>http://10.0.0.99/private</XAddr></Media></Capabilities>").is_err());
    }
}
