use super::{Service, UpnpDevice, soap};
use crate::{
    DeleteUpnpPortMappingInput, UpnpGateway, UpnpPortMapping, UpnpPortMappingInput,
    UpnpPortProtocol,
};
use anyhow::{Context, Result};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use tokio::net::UdpSocket;

const MAX_MAPPINGS: u32 = 256;
const MAX_LEASE_SECONDS: u32 = 7 * 24 * 60 * 60;

pub(crate) async fn describe_gateway(
    client: &reqwest::Client,
    device: &UpnpDevice,
) -> Option<UpnpGateway> {
    let service = device.connection_service()?;
    let external_address = external_address(client, service).await;
    let local_address = local_address(&service.control_url).await;
    let mappings = list_mappings(client, service).await;
    let (mappings, mappings_truncated, error) = match mappings {
        Ok(result) => (result.mappings, result.truncated, None),
        Err(error) => {
            tracing::debug!(%error, gateway = %device.name, "could not enumerate IGD port mappings");
            (
                Vec::new(),
                false,
                Some("Port mappings are unavailable from this gateway".into()),
            )
        }
    };
    Some(UpnpGateway {
        id: super::address(&device.udn),
        name: device.name.clone(),
        manufacturer: device.manufacturer.clone(),
        model: device.model.clone(),
        external_address,
        local_address,
        mappings,
        mappings_truncated,
        error,
    })
}

pub(crate) async fn add_mapping(
    client: &reqwest::Client,
    device: &UpnpDevice,
    input: &UpnpPortMappingInput,
) -> Result<()> {
    validate_mapping(input)?;
    let service = connection_service(device)?;
    let remote_host = input.remote_host.as_deref().unwrap_or_default();
    let external_port = input.external_port.to_string();
    let internal_port = input.internal_port.to_string();
    let enabled = if input.enabled { "1" } else { "0" };
    let lease = input.lease_seconds.to_string();
    soap::action(
        client,
        service,
        "AddPortMapping",
        &[
            ("NewRemoteHost", remote_host),
            ("NewExternalPort", &external_port),
            ("NewProtocol", input.protocol.as_igd()),
            ("NewInternalPort", &internal_port),
            ("NewInternalClient", input.internal_client.trim()),
            ("NewEnabled", enabled),
            ("NewPortMappingDescription", input.description.trim()),
            ("NewLeaseDuration", &lease),
        ],
    )
    .await
    .map(|_| ())
    .context("gateway rejected AddPortMapping")
}

pub(crate) async fn delete_mapping(
    client: &reqwest::Client,
    device: &UpnpDevice,
    input: &DeleteUpnpPortMappingInput,
) -> Result<()> {
    validate_delete(input)?;
    let service = connection_service(device)?;
    let remote_host = input.remote_host.as_deref().unwrap_or_default();
    let external_port = input.external_port.to_string();
    soap::action(
        client,
        service,
        "DeletePortMapping",
        &[
            ("NewRemoteHost", remote_host),
            ("NewExternalPort", &external_port),
            ("NewProtocol", input.protocol.as_igd()),
        ],
    )
    .await
    .map(|_| ())
    .context("gateway rejected DeletePortMapping")
}

struct MappingList {
    mappings: Vec<UpnpPortMapping>,
    truncated: bool,
}

async fn list_mappings(client: &reqwest::Client, service: &Service) -> Result<MappingList> {
    let reported = soap::action(client, service, "GetPortMappingNumberOfEntries", &[])
        .await
        .ok()
        .and_then(|values| parse::<u32>(&values, "NewPortMappingNumberOfEntries"));
    let limit = reported.unwrap_or(MAX_MAPPINGS).min(MAX_MAPPINGS);
    let mut mappings = Vec::new();
    for index in 0..limit {
        let index = index.to_string();
        let values = match soap::action(
            client,
            service,
            "GetGenericPortMappingEntry",
            &[("NewPortMappingIndex", &index)],
        )
        .await
        {
            Ok(values) => values,
            Err(error) if reported.is_none() => {
                if mappings.is_empty() {
                    tracing::trace!(%error, "IGD returned no generic port mappings");
                }
                break;
            }
            Err(error) => return Err(error).context("could not read reported port mapping"),
        };
        mappings.push(parse_mapping(&values)?);
    }
    mappings.sort_by_key(|mapping| (mapping.external_port, mapping.protocol.as_igd()));
    Ok(MappingList {
        truncated: reported.is_some_and(|count| count > MAX_MAPPINGS),
        mappings,
    })
}

fn parse_mapping(values: &std::collections::HashMap<String, String>) -> Result<UpnpPortMapping> {
    let protocol = match required(values, "NewProtocol")?
        .to_ascii_uppercase()
        .as_str()
    {
        "TCP" => UpnpPortProtocol::Tcp,
        "UDP" => UpnpPortProtocol::Udp,
        _ => anyhow::bail!("gateway returned an unsupported port mapping protocol"),
    };
    Ok(UpnpPortMapping {
        remote_host: values
            .get("NewRemoteHost")
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
        external_port: parse_required(values, "NewExternalPort")?,
        protocol,
        internal_port: parse_required(values, "NewInternalPort")?,
        internal_client: required(values, "NewInternalClient")?.to_owned(),
        enabled: matches!(
            required(values, "NewEnabled")?
                .to_ascii_lowercase()
                .as_str(),
            "1" | "true" | "yes"
        ),
        description: values
            .get("NewPortMappingDescription")
            .cloned()
            .unwrap_or_default(),
        lease_seconds: parse(values, "NewLeaseDuration").unwrap_or_default(),
    })
}

fn validate_mapping(input: &UpnpPortMappingInput) -> Result<()> {
    anyhow::ensure!(input.external_port > 0, "external port must be non-zero");
    anyhow::ensure!(input.internal_port > 0, "internal port must be non-zero");
    let client = input
        .internal_client
        .trim()
        .parse::<Ipv4Addr>()
        .context("internal client must be an IPv4 address")?;
    anyhow::ensure!(
        client.is_private() || client.is_link_local(),
        "internal client must be a private local IPv4 address"
    );
    validate_remote_host(input.remote_host.as_deref())?;
    anyhow::ensure!(
        input.description.trim().len() <= 64 && !input.description.chars().any(char::is_control),
        "description must be at most 64 printable characters"
    );
    anyhow::ensure!(
        input.lease_seconds <= MAX_LEASE_SECONDS,
        "lease may be permanent or at most seven days"
    );
    Ok(())
}

fn validate_delete(input: &DeleteUpnpPortMappingInput) -> Result<()> {
    anyhow::ensure!(input.external_port > 0, "external port must be non-zero");
    validate_remote_host(input.remote_host.as_deref())
}

fn validate_remote_host(value: Option<&str>) -> Result<()> {
    if let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) {
        value
            .parse::<IpAddr>()
            .context("remote host must be an IP address")?;
    }
    Ok(())
}

fn connection_service(device: &UpnpDevice) -> Result<&Service> {
    device
        .connection_service()
        .context("device has no WAN connection service")
}

async fn external_address(client: &reqwest::Client, service: &Service) -> Option<String> {
    soap::action(client, service, "GetExternalIPAddress", &[])
        .await
        .ok()?
        .get("NewExternalIPAddress")
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

async fn local_address(url: &reqwest::Url) -> Option<String> {
    let host = url.host_str()?.parse::<IpAddr>().ok()?;
    let port = url.port_or_known_default()?;
    let socket = UdpSocket::bind(if host.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    })
    .await
    .ok()?;
    socket.connect(SocketAddr::new(host, port)).await.ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

fn required<'a>(
    values: &'a std::collections::HashMap<String, String>,
    key: &str,
) -> Result<&'a str> {
    values
        .get(key)
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .with_context(|| format!("gateway omitted {key}"))
}

fn parse<T: std::str::FromStr>(
    values: &std::collections::HashMap<String, String>,
    key: &str,
) -> Option<T> {
    values.get(key)?.trim().parse().ok()
}

fn parse_required<T: std::str::FromStr>(
    values: &std::collections::HashMap<String, String>,
    key: &str,
) -> Result<T> {
    required(values, key)?
        .trim()
        .parse()
        .map_err(|_| anyhow::anyhow!("gateway returned invalid {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn read_request(stream: &mut tokio::net::TcpStream) -> String {
        let mut bytes = Vec::new();
        loop {
            let mut chunk = [0; 2048];
            let read = stream.read(&mut chunk).await.expect("read");
            if read == 0 {
                break;
            }
            bytes.extend_from_slice(&chunk[..read]);
            let text = String::from_utf8_lossy(&bytes);
            let Some(header_end) = text.find("\r\n\r\n") else {
                continue;
            };
            let content_length = text[..header_end]
                .lines()
                .find_map(|line| {
                    line.to_ascii_lowercase()
                        .strip_prefix("content-length: ")
                        .map(str::to_owned)
                })
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or_default();
            if bytes.len() >= header_end + 4 + content_length {
                break;
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn input() -> UpnpPortMappingInput {
        UpnpPortMappingInput {
            remote_host: None,
            external_port: 8096,
            protocol: UpnpPortProtocol::Tcp,
            internal_port: 8096,
            internal_client: "10.0.0.20".into(),
            enabled: true,
            description: "Jellyfin".into(),
            lease_seconds: 0,
        }
    }

    #[test]
    fn accepts_only_bounded_local_mapping_targets() {
        assert!(validate_mapping(&input()).is_ok());
        let mut public = input();
        public.internal_client = "8.8.8.8".into();
        assert!(validate_mapping(&public).is_err());
        let mut long_lease = input();
        long_lease.lease_seconds = MAX_LEASE_SECONDS + 1;
        assert!(validate_mapping(&long_lease).is_err());
    }

    #[test]
    fn parses_authoritative_generic_mapping_entries() {
        let values = HashMap::from([
            ("NewRemoteHost".into(), "".into()),
            ("NewExternalPort".into(), "8096".into()),
            ("NewProtocol".into(), "TCP".into()),
            ("NewInternalPort".into(), "8096".into()),
            ("NewInternalClient".into(), "10.0.0.20".into()),
            ("NewEnabled".into(), "1".into()),
            ("NewPortMappingDescription".into(), "Jellyfin".into()),
            ("NewLeaseDuration".into(), "3600".into()),
        ]);
        let mapping = parse_mapping(&values).expect("mapping");
        assert_eq!(mapping.protocol, UpnpPortProtocol::Tcp);
        assert_eq!(mapping.internal_client, "10.0.0.20");
        assert_eq!(mapping.lease_seconds, 3600);
        assert!(mapping.enabled);
    }

    #[tokio::test]
    async fn authors_standard_add_and_delete_actions() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let endpoint = format!("http://{}/control", listener.local_addr().expect("address"));
        let service = Service {
            service_type: "urn:schemas-upnp-org:service:WANIPConnection:2".into(),
            scpd_url: None,
            control_url: reqwest::Url::parse(&endpoint).expect("url"),
            event_sub_url: None,
        };
        let device = UpnpDevice {
            udn: "uuid:gateway".into(),
            name: "Gateway".into(),
            manufacturer: None,
            model: None,
            location: reqwest::Url::parse("http://127.0.0.1/root.xml").expect("url"),
            device_type: "urn:schemas-upnp-org:device:InternetGatewayDevice:2".into(),
            services: vec![service],
        };
        let server = tokio::spawn(async move {
            let mut requests = Vec::new();
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().await.expect("accept");
                requests.push(read_request(&mut stream).await);
                stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 74\r\nConnection: close\r\n\r\n<s:Envelope xmlns:s=\"urn:soap\"><s:Body><u:Response/></s:Body></s:Envelope>").await.expect("response");
            }
            requests
        });
        let client = reqwest::Client::new();
        add_mapping(&client, &device, &input()).await.expect("add");
        delete_mapping(
            &client,
            &device,
            &DeleteUpnpPortMappingInput {
                remote_host: None,
                external_port: 8096,
                protocol: UpnpPortProtocol::Tcp,
            },
        )
        .await
        .expect("delete");
        let requests = server.await.expect("server");
        assert!(requests[0].contains("#AddPortMapping\""));
        assert!(requests[0].contains("<NewInternalClient>10.0.0.20</NewInternalClient>"));
        assert!(requests[1].contains("#DeletePortMapping\""));
        assert!(requests[1].contains("<NewExternalPort>8096</NewExternalPort>"));
    }
}
