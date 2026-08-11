use super::{ServiceClient, xml};
use anyhow::{Context, Result};
use reqwest::Url;

const DEVICE_NAMESPACE: &str = "http://www.onvif.org/ver10/device/wsdl";
const MEDIA_NAMESPACE: &str = "http://www.onvif.org/ver10/media/wsdl";
const MEDIA2_NAMESPACE: &str = "http://www.onvif.org/ver20/media/wsdl";
const EVENTS_NAMESPACE: &str = "http://www.onvif.org/ver10/events/wsdl";
const PTZ_NAMESPACE: &str = "http://www.onvif.org/ver20/ptz/wsdl";
const IMAGING_NAMESPACE: &str = "http://www.onvif.org/ver20/imaging/wsdl";
const RECORDING_NAMESPACE: &str = "http://www.onvif.org/ver10/recording/wsdl";
const SEARCH_NAMESPACE: &str = "http://www.onvif.org/ver10/search/wsdl";
const REPLAY_NAMESPACE: &str = "http://www.onvif.org/ver10/replay/wsdl";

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
    pub recording: Option<Url>,
    pub search: Option<Url>,
    pub replay: Option<Url>,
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
    let services = client
        .action(
            device_service,
            &format!("{DEVICE_NAMESPACE}/GetServices"),
            &format!("<tds:GetServices xmlns:tds=\"{DEVICE_NAMESPACE}\"><tds:IncludeCapability>false</tds:IncludeCapability></tds:GetServices>"),
        )
        .await
        .ok();
    parse_capabilities(client, &response, services.as_deref())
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

fn parse_capabilities(
    client: &ServiceClient,
    xml: &str,
    services: Option<&str>,
) -> Result<ServiceEndpoints> {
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
    let mut endpoints = ServiceEndpoints {
        media: endpoint("Media")?,
        media2: endpoint("Media2")?,
        events: endpoint("Events")?,
        ptz: endpoint("PTZ")?,
        imaging: endpoint("Imaging")?,
        recording: endpoint("Recording")?,
        search: endpoint("Search")?,
        replay: endpoint("Replay")?,
    };
    if let Some(services) = services {
        merge_services(client, services, &mut endpoints)?;
    }
    Ok(endpoints)
}

fn merge_services(
    client: &ServiceClient,
    payload: &str,
    endpoints: &mut ServiceEndpoints,
) -> Result<()> {
    let values = xml::elements(payload, 2 * 1024 * 1024)?;
    let mut namespace = None::<&str>;
    for value in &values {
        match value.path.last().map(String::as_str) {
            Some("Namespace") if value.path.iter().any(|name| name == "Service") => {
                namespace = Some(value.text.trim());
            }
            Some("XAddr") if value.path.iter().any(|name| name == "Service") => {
                if let Some(slot) = service_slot(endpoints, namespace.take()) {
                    let endpoint = client.endpoint(value.text.trim())?;
                    if slot.is_none() {
                        *slot = Some(endpoint);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn service_slot<'a>(
    endpoints: &'a mut ServiceEndpoints,
    namespace: Option<&str>,
) -> Option<&'a mut Option<Url>> {
    match namespace? {
        MEDIA_NAMESPACE => Some(&mut endpoints.media),
        MEDIA2_NAMESPACE => Some(&mut endpoints.media2),
        EVENTS_NAMESPACE => Some(&mut endpoints.events),
        PTZ_NAMESPACE => Some(&mut endpoints.ptz),
        IMAGING_NAMESPACE => Some(&mut endpoints.imaging),
        RECORDING_NAMESPACE => Some(&mut endpoints.recording),
        SEARCH_NAMESPACE => Some(&mut endpoints.search),
        REPLAY_NAMESPACE => Some(&mut endpoints.replay),
        _ => None,
    }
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
        let capabilities = parse_capabilities(&client(), "<Envelope><Body><GetCapabilitiesResponse><Capabilities><Media><XAddr>http://10.0.0.20/onvif/media</XAddr></Media><Events><XAddr>http://10.0.0.20/onvif/events</XAddr></Events><PTZ><XAddr>http://10.0.0.20/onvif/ptz</XAddr></PTZ></Capabilities></GetCapabilitiesResponse></Body></Envelope>", None).expect("capabilities");
        assert_eq!(
            capabilities.media.as_ref().and_then(Url::host_str),
            Some("10.0.0.20")
        );
        assert!(capabilities.events.is_some());
        assert!(parse_capabilities(&client(), "<Capabilities><Media><XAddr>http://10.0.0.99/private</XAddr></Media></Capabilities>", None).is_err());
    }

    #[test]
    fn discovers_media2_and_other_services_from_the_standard_service_catalogue() {
        let mut endpoints = ServiceEndpoints::default();
        merge_services(&client(), r#"<GetServicesResponse><Service><Namespace>http://www.onvif.org/ver20/media/wsdl</Namespace><XAddr>http://10.0.0.20/onvif/media2</XAddr></Service><Service><Namespace>http://www.onvif.org/ver20/imaging/wsdl</Namespace><XAddr>http://10.0.0.20/onvif/imaging</XAddr></Service><Service><Namespace>http://www.onvif.org/ver10/recording/wsdl</Namespace><XAddr>http://10.0.0.20/onvif/recording</XAddr></Service><Service><Namespace>http://www.onvif.org/ver10/search/wsdl</Namespace><XAddr>http://10.0.0.20/onvif/search</XAddr></Service><Service><Namespace>http://www.onvif.org/ver10/replay/wsdl</Namespace><XAddr>http://10.0.0.20/onvif/replay</XAddr></Service><Service><Namespace>urn:vendor:private</Namespace><XAddr>http://10.0.0.99/private</XAddr></Service></GetServicesResponse>"#, &mut endpoints).expect("services");
        assert_eq!(
            endpoints.media2.as_ref().map(Url::path),
            Some("/onvif/media2")
        );
        assert_eq!(
            endpoints.imaging.as_ref().map(Url::path),
            Some("/onvif/imaging")
        );
        assert!(endpoints.media.is_none());
        assert_eq!(
            endpoints.recording.as_ref().map(Url::path),
            Some("/onvif/recording")
        );
        assert_eq!(
            endpoints.search.as_ref().map(Url::path),
            Some("/onvif/search")
        );
        assert_eq!(
            endpoints.replay.as_ref().map(Url::path),
            Some("/onvif/replay")
        );
    }
}
