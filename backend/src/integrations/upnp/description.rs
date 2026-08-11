use super::http;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::net::{IpAddr, SocketAddr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    pub service_type: String,
    pub scpd_url: Option<reqwest::Url>,
    pub control_url: reqwest::Url,
    pub event_sub_url: Option<reqwest::Url>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpnpDevice {
    pub udn: String,
    pub name: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub location: reqwest::Url,
    pub device_type: String,
    pub services: Vec<Service>,
}

impl UpnpDevice {
    pub fn service(&self, name: &str) -> Option<&Service> {
        service_matching(&self.services, &[name])
    }

    pub fn connection_service(&self) -> Option<&Service> {
        service_matching(&self.services, &["WANIPConnection", "WANPPPConnection"])
    }

    pub fn common_interface_service(&self) -> Option<&Service> {
        service_matching(&self.services, &["WANCommonInterfaceConfig"])
    }

    pub fn av_transport_service(&self) -> Option<&Service> {
        service_matching(&self.services, &["AVTransport"])
    }

    pub fn rendering_control_service(&self) -> Option<&Service> {
        service_matching(&self.services, &["RenderingControl"])
    }

    pub fn content_directory_service(&self) -> Option<&Service> {
        service_matching(&self.services, &["ContentDirectory"])
    }

    pub fn connection_manager_service(&self) -> Option<&Service> {
        service_matching(&self.services, &["ConnectionManager"])
    }
}

fn service_matching<'a>(services: &'a [Service], names: &[&str]) -> Option<&'a Service> {
    services.iter().find(|service| {
        names.iter().any(|name| {
            service
                .service_type
                .split(':')
                .nth_back(1)
                .is_some_and(|candidate| candidate == *name)
        })
    })
}

#[derive(Debug, Deserialize)]
struct RootDescription {
    #[serde(rename = "URLBase", default)]
    url_base: String,
    device: XmlDevice,
}

#[derive(Debug, Deserialize)]
struct XmlDevice {
    #[serde(rename = "deviceType", default)]
    device_type: String,
    #[serde(rename = "friendlyName", default)]
    friendly_name: String,
    #[serde(default)]
    manufacturer: String,
    #[serde(rename = "modelName", default)]
    model_name: String,
    #[serde(rename = "UDN", default)]
    udn: String,
    #[serde(rename = "serviceList", default)]
    service_list: XmlServiceList,
    #[serde(rename = "deviceList", default)]
    device_list: XmlDeviceList,
}

#[derive(Debug, Default, Deserialize)]
struct XmlServiceList {
    #[serde(rename = "service", default)]
    services: Vec<XmlService>,
}

#[derive(Debug, Deserialize)]
struct XmlService {
    #[serde(rename = "serviceType", default)]
    service_type: String,
    #[serde(rename = "SCPDURL", default)]
    scpd_url: String,
    #[serde(rename = "controlURL", default)]
    control_url: String,
    #[serde(rename = "eventSubURL", default)]
    event_sub_url: String,
}

#[derive(Debug, Default, Deserialize)]
struct XmlDeviceList {
    #[serde(rename = "device", default)]
    devices: Vec<XmlDevice>,
}

pub(super) async fn fetch(
    client: &reqwest::Client,
    location: &str,
    source: SocketAddr,
) -> Result<UpnpDevice> {
    let location = validated_location(location, source)?;
    let body = http::bounded_body(client.get(location.clone()).send().await?).await?;
    parse(&body, location)
}

fn validated_location(value: &str, source: SocketAddr) -> Result<reqwest::Url> {
    let url = reqwest::Url::parse(value).context("invalid UPnP description URL")?;
    anyhow::ensure!(
        matches!(url.scheme(), "http" | "https"),
        "unsupported UPnP description scheme"
    );
    let host = url.host_str().and_then(|host| host.parse::<IpAddr>().ok());
    anyhow::ensure!(
        host == Some(source.ip()),
        "UPnP description host does not match responder"
    );
    Ok(url)
}

fn parse(body: &[u8], location: reqwest::Url) -> Result<UpnpDevice> {
    let root: RootDescription =
        quick_xml::de::from_reader(body).context("invalid UPnP device description")?;
    anyhow::ensure!(
        !root.device.udn.trim().is_empty(),
        "UPnP description has no UDN"
    );
    let base = if root.url_base.trim().is_empty() {
        location.clone()
    } else {
        location
            .join(root.url_base.trim())
            .context("invalid UPnP URLBase")?
    };
    let mut xml_services = Vec::new();
    collect_services(&root.device, &mut xml_services);
    let services = xml_services
        .into_iter()
        .filter(|service| !service.service_type.is_empty() && !service.control_url.is_empty())
        .filter_map(|service| {
            let control_url = base.join(&service.control_url).ok()?;
            (control_url.host_str() == location.host_str()).then(|| Service {
                service_type: service.service_type.clone(),
                scpd_url: service_url(&base, &location, &service.scpd_url),
                event_sub_url: event_url(&base, &location, &service.event_sub_url),
                control_url,
            })
        })
        .collect();
    Ok(UpnpDevice {
        udn: root.device.udn.trim().to_owned(),
        name: nonempty(&root.device.friendly_name).unwrap_or_else(|| "UPnP device".into()),
        manufacturer: nonempty(&root.device.manufacturer),
        model: nonempty(&root.device.model_name),
        location,
        device_type: root.device.device_type,
        services,
    })
}

fn service_url(base: &reqwest::Url, location: &reqwest::Url, value: &str) -> Option<reqwest::Url> {
    let url = base.join(value.trim()).ok()?;
    (!value.trim().is_empty()
        && matches!(url.scheme(), "http" | "https")
        && url.host_str() == location.host_str())
    .then_some(url)
}

fn event_url(base: &reqwest::Url, location: &reqwest::Url, value: &str) -> Option<reqwest::Url> {
    service_url(base, location, value)
}

fn collect_services<'a>(device: &'a XmlDevice, output: &mut Vec<&'a XmlService>) {
    output.extend(device.service_list.services.iter());
    for child in &device.device_list.devices {
        collect_services(child, output);
    }
}

fn nonempty(value: &str) -> Option<String> {
    (!value.trim().is_empty()).then(|| value.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_igd_services_and_relative_urls() {
        let xml = br#"<?xml version="1.0"?>
          <root><URLBase>http://10.0.0.1:5000/</URLBase><device>
          <deviceType>urn:schemas-upnp-org:device:InternetGatewayDevice:2</deviceType>
          <friendlyName>Fibre Gateway</friendlyName><manufacturer>Example</manufacturer>
          <modelName>Router 2</modelName><UDN>uuid:gateway</UDN><deviceList><device>
          <serviceList><service><serviceType>urn:schemas-upnp-org:service:WANIPConnection:2</serviceType>
          <SCPDURL>/service/ip.xml</SCPDURL><controlURL>/ctl/ip</controlURL><eventSubURL>/evt/ip</eventSubURL></service><service>
          <serviceType>urn:schemas-upnp-org:service:WANCommonInterfaceConfig:1</serviceType>
          <controlURL>/ctl/common</controlURL></service></serviceList>
          </device></deviceList></device></root>"#;
        let device = parse(
            xml,
            reqwest::Url::parse("http://10.0.0.1/root.xml").expect("url"),
        )
        .expect("description");
        assert_eq!(device.name, "Fibre Gateway");
        assert_eq!(device.services.len(), 2);
        assert_eq!(
            device
                .connection_service()
                .expect("connection")
                .control_url
                .as_str(),
            "http://10.0.0.1:5000/ctl/ip"
        );
        assert!(device.common_interface_service().is_some());
        assert!(device.service("WANIPConnection").is_some());
        assert_eq!(
            device
                .connection_service()
                .and_then(|service| service.scpd_url.as_ref())
                .map(reqwest::Url::as_str),
            Some("http://10.0.0.1:5000/service/ip.xml")
        );
        assert_eq!(
            device
                .connection_service()
                .and_then(|service| service.event_sub_url.as_ref())
                .map(reqwest::Url::as_str),
            Some("http://10.0.0.1:5000/evt/ip")
        );
    }

    #[test]
    fn rejects_description_locations_from_a_different_host() {
        let source: SocketAddr = "10.0.0.1:1900".parse().expect("source");
        assert!(validated_location("http://10.0.0.2/root.xml", source).is_err());
    }
}
