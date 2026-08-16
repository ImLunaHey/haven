use std::time::Duration;

use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::{Datelike, Utc};
use rcgen::{CertificateParams, DistinguishedName, DnType, KeyPair, PKCS_RSA_SHA256, RsaKeySize};
use serde::Serialize;

use super::{BoschShcError, client::controller_host};

#[derive(Debug, Clone)]
pub struct PairingRequest {
    pub id: String,
    pub name: String,
    pub host: String,
    pub system_password: String,
}

#[derive(Debug, Clone)]
pub struct PairingResult {
    pub client_certificate: String,
    pub client_private_key: String,
}

#[derive(Serialize)]
struct Registration<'a> {
    #[serde(rename = "@type")]
    kind: &'static str,
    id: &'a str,
    name: &'static str,
    #[serde(rename = "primaryRole")]
    primary_role: &'static str,
    certificate: String,
}

pub async fn pair(
    request: &PairingRequest,
    timeout_seconds: u64,
) -> Result<PairingResult, BoschShcError> {
    validate_request(request)?;
    let host = controller_host(&request.host)?;
    let client_id = format!(
        "oss_haven_{}_{}",
        request.id,
        &uuid::Uuid::new_v4().simple().to_string()[..12]
    );
    let (certificate, private_key) = generate_identity(&client_id)?;
    let root = reqwest::Certificate::from_pem(include_bytes!("bosch_root_ca.pem"))
        .map_err(|_| BoschShcError::Request)?;
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_seconds))
        .redirect(reqwest::redirect::Policy::none())
        .tls_certs_only([root])
        .tls_danger_accept_invalid_hostnames(true)
        .build()
        .map_err(|_| BoschShcError::Request)?;
    let registration = Registration {
        kind: "client",
        id: &client_id,
        name: "oss_Haven_Binding",
        primary_role: "ROLE_RESTRICTED_CLIENT",
        certificate: controller_pem(&certificate),
    };
    let response = http
        .post(format!("https://{host}:8443/smarthome/clients"))
        .header(
            "Systempassword",
            STANDARD.encode(request.system_password.as_bytes()),
        )
        .json(&registration)
        .send()
        .await
        .map_err(|_| BoschShcError::Request)?;
    match response.status() {
        reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN => {
            Err(BoschShcError::Rejected(
                "check the system password and press the controller button during pairing".into(),
            ))
        }
        status if !status.is_success() => Err(BoschShcError::Http(status)),
        _ => Ok(PairingResult {
            client_certificate: certificate,
            client_private_key: private_key,
        }),
    }
}

fn validate_request(request: &PairingRequest) -> Result<(), BoschShcError> {
    if request.system_password.is_empty()
        || request.system_password.len() > 1024
        || request.system_password.chars().any(char::is_control)
    {
        return Err(BoschShcError::InvalidResponse(
            "system password is invalid".into(),
        ));
    }
    if request.id.is_empty()
        || request.id.len() > 64
        || !request
            .id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(BoschShcError::InvalidResponse(
            "controller id is invalid".into(),
        ));
    }
    if request.name.trim().is_empty()
        || request.name.len() > 128
        || request.name.chars().any(char::is_control)
    {
        return Err(BoschShcError::InvalidResponse(
            "controller name is invalid".into(),
        ));
    }
    controller_host(&request.host)?;
    Ok(())
}

fn generate_identity(client_id: &str) -> Result<(String, String), BoschShcError> {
    let key = KeyPair::generate_rsa_for(&PKCS_RSA_SHA256, RsaKeySize::_2048)
        .map_err(|_| BoschShcError::Request)?;
    let mut params =
        CertificateParams::new(Vec::<String>::new()).map_err(|_| BoschShcError::Request)?;
    let year = Utc::now().year();
    params.not_before = rcgen::date_time_ymd(year, 1, 1);
    params.not_after = rcgen::date_time_ymd(year + 10, 12, 31);
    let mut name = DistinguishedName::new();
    name.push(DnType::CommonName, client_id);
    name.push(DnType::OrganizationName, "Haven");
    params.distinguished_name = name;
    let certificate = params
        .self_signed(&key)
        .map_err(|_| BoschShcError::Request)?;
    Ok((certificate.pem(), key.serialize_pem()))
}

fn controller_pem(certificate: &str) -> String {
    let body = certificate
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect::<String>();
    format!("-----BEGIN CERTIFICATE-----\r{body}\r-----END CERTIFICATE-----")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_identity_is_rsa_pkcs8_and_accepted_by_reqwest() {
        let (certificate, private_key) = generate_identity("oss_haven_test").unwrap();
        assert!(certificate.contains("BEGIN CERTIFICATE"));
        assert!(private_key.contains("BEGIN PRIVATE KEY"));
        reqwest::Identity::from_pem(format!("{certificate}\n{private_key}").as_bytes()).unwrap();
        let registration = controller_pem(&certificate);
        assert_eq!(registration.matches('\r').count(), 2);
        assert!(!registration.contains('\n'));
    }

    #[test]
    fn pairing_rejects_public_controller_addresses() {
        let request = PairingRequest {
            id: "home".into(),
            name: "Home".into(),
            host: "8.8.8.8".into(),
            system_password: "private".into(),
        };
        assert!(validate_request(&request).is_err());
    }
}
