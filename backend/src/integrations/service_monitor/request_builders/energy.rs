use anyhow::Result;
use reqwest::{Client, RequestBuilder};

use crate::config::{ServiceKind, ServiceTargetConfig};

use super::super::{
    ResponseFormat,
    urls::{endpoint, path, required_token},
};

pub(in crate::integrations::service_monitor) fn build_energy_request(
    client: &Client,
    target: &ServiceTargetConfig,
) -> Result<Option<(RequestBuilder, ResponseFormat)>> {
    use ServiceKind::*;
    let mut url = endpoint(target, path(target.kind))?;
    let request = client.get(url.clone());
    let request = match target.kind {
        EnphaseEnvoy | GrowattServer | Powerwall | Wallbox | VictronGx | Homevolt
        | KostalPlenticore | Apsystems => request.bearer_auth(required_token(target)?),
        Solaredge | Emoncms => {
            url.query_pairs_mut()
                .append_pair("api_key", required_token(target)?);
            client.get(url)
        }
        Solax => request.header("tokenId", required_token(target)?),
        Pvoutput => request
            .header("X-Pvoutput-Apikey", required_token(target)?)
            .header("X-Pvoutput-SystemId", target.username.trim()),
        Fronius | Sma | TeslaWallConnector | Iotawatt | Youless => request,
        _ => return Ok(None),
    };
    Ok(Some((request, ResponseFormat::Json)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(kind: ServiceKind) -> ServiceTargetConfig {
        ServiceTargetConfig {
            kind,
            base_url: "https://energy.example.test".into(),
            token: "token".into(),
            username: "system-id".into(),
            ..ServiceTargetConfig::default()
        }
    }

    #[test]
    fn applies_bearer_query_and_pvoutput_authentication() {
        let client = Client::new();
        let powerwall = build_energy_request(&client, &target(ServiceKind::Powerwall))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(powerwall.headers().contains_key("authorization"));

        let solar_edge = build_energy_request(&client, &target(ServiceKind::Solaredge))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert!(solar_edge.url().query().unwrap().contains("api_key=token"));

        let pvoutput = build_energy_request(&client, &target(ServiceKind::Pvoutput))
            .unwrap()
            .unwrap()
            .0
            .build()
            .unwrap();
        assert_eq!(pvoutput.headers()["x-pvoutput-systemid"], "system-id");
    }
}
