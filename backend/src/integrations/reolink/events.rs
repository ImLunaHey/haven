use reqwest::Url;
use serde_json::{Value, json};

use crate::integrations::onvif::{Credentials, ServiceClient};

use super::{Client, ReolinkError};

impl Client {
    pub async fn event_service(
        &self,
        timeout_seconds: u64,
    ) -> Result<(ServiceClient, Url), ReolinkError> {
        let response = self
            .batch(vec![json!({"cmd":"GetNetPort","action":0,"param":{}})])
            .await?;
        let port = response
            .first()
            .filter(|item| item.get("code").and_then(Value::as_i64) == Some(0))
            .and_then(|item| item.pointer("/value/NetPort"))
            .filter(|ports| {
                ports
                    .get("onvifEnable")
                    .and_then(Value::as_i64)
                    .unwrap_or(1)
                    == 1
            })
            .and_then(|ports| ports.get("onvifPort"))
            .and_then(Value::as_u64)
            .and_then(|port| u16::try_from(port).ok())
            .filter(|port| *port > 0)
            .ok_or(ReolinkError::UnsupportedCommand)?;
        let endpoint = Url::parse(&format!("http://{}:{port}/onvif/event_service", self.host))
            .map_err(|error| ReolinkError::InvalidResponse(error.to_string()))?;
        let client = ServiceClient::new(
            &endpoint,
            Some(Credentials {
                username: self.username.clone(),
                password: self.password.clone(),
            }),
            true,
            timeout_seconds,
        )
        .map_err(|error| ReolinkError::InvalidResponse(error.to_string()))?;
        Ok((client, endpoint))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_endpoint_is_fixed_to_the_configured_host() {
        let endpoint = Url::parse("http://camera.local:8000/onvif/event_service").expect("URL");
        let client = ServiceClient::new(&endpoint, None, true, 2).expect("client");
        assert!(
            client
                .endpoint("http://camera.local:8000/onvif/subscription/1")
                .is_ok()
        );
        assert!(
            client
                .endpoint("http://10.0.0.99/onvif/subscription/1")
                .is_err()
        );
    }
}
