use std::time::{Duration, Instant};

use reqwest::{Client, header};
use serde::Deserialize;

use super::{PsnError, rate_limit::RequestPacer, service_error};

const AUTH_BASE_URL: &str = "https://ca.account.sony.com/api/authz/v3/oauth";
const CLIENT_ID: &str = "09515159-7237-4370-9b40-3806e67c0891";
const REDIRECT_URI: &str = "com.scee.psxandroid.scecompcall://redirect";
const SCOPE: &str = "psn:mobile.v2.core psn:clientapp";
const BASIC_AUTH: &str =
    "Basic MDk1MTUxNTktNzIzNy00MzcwLTliNDAtMzgwNmU2N2MwODkxOnVjUGprYTV0bnRCMktxc1A=";

pub(super) struct Credentials {
    pub(super) access_token: String,
    refresh_token: String,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    expires_in: u64,
}

pub(super) async fn authenticate(
    client: &Client,
    pacer: &RequestPacer,
    npsso: &str,
) -> Result<Credentials, PsnError> {
    let npsso = parse_npsso(npsso)?;
    pacer.wait().await;
    let response = client
        .get(format!("{AUTH_BASE_URL}/authorize"))
        .query(&[
            ("access_type", "offline"),
            ("client_id", CLIENT_ID),
            ("redirect_uri", REDIRECT_URI),
            ("response_type", "code"),
            ("scope", SCOPE),
        ])
        .header(header::COOKIE, format!("npsso={npsso}"))
        .send()
        .await?;
    let location = response
        .headers()
        .get(header::LOCATION)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| PsnError::Authentication("the NPSSO credential was rejected".into()))?;
    let code = access_code(location)?;
    let tokens = exchange_code(client, pacer, &code).await?;
    let refresh_token = tokens.refresh_token.ok_or_else(|| {
        PsnError::InvalidResponse("the authorization response omitted its refresh token".into())
    })?;
    Ok(Credentials {
        access_token: tokens.access_token,
        refresh_token,
        expires_at: expiry(tokens.expires_in),
    })
}

pub(super) async fn refresh(
    client: &Client,
    pacer: &RequestPacer,
    credentials: &mut Credentials,
) -> Result<(), PsnError> {
    pacer.wait().await;
    let response = client
        .post(format!("{AUTH_BASE_URL}/token"))
        .header(header::AUTHORIZATION, BASIC_AUTH)
        .form(&[
            ("refresh_token", credentials.refresh_token.as_str()),
            ("grant_type", "refresh_token"),
            ("token_format", "jwt"),
            ("scope", SCOPE),
        ])
        .send()
        .await?;
    let tokens = parse_token_response(response).await?;
    credentials.access_token = tokens.access_token;
    if let Some(refresh_token) = tokens.refresh_token {
        credentials.refresh_token = refresh_token;
    }
    credentials.expires_at = expiry(tokens.expires_in);
    Ok(())
}

pub(super) fn needs_refresh(credentials: &Credentials) -> bool {
    credentials.expires_at <= Instant::now() + Duration::from_secs(60)
}

async fn exchange_code(
    client: &Client,
    pacer: &RequestPacer,
    code: &str,
) -> Result<TokenResponse, PsnError> {
    pacer.wait().await;
    let response = client
        .post(format!("{AUTH_BASE_URL}/token"))
        .header(header::AUTHORIZATION, BASIC_AUTH)
        .form(&[
            ("code", code),
            ("redirect_uri", REDIRECT_URI),
            ("grant_type", "authorization_code"),
            ("token_format", "jwt"),
        ])
        .send()
        .await?;
    parse_token_response(response).await
}

async fn parse_token_response(response: reqwest::Response) -> Result<TokenResponse, PsnError> {
    if matches!(
        response.status(),
        reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN
    ) {
        return Err(PsnError::Authentication(
            "the saved credential is no longer authorised".into(),
        ));
    }
    if !response.status().is_success() {
        return Err(service_error(&response));
    }
    response
        .json::<TokenResponse>()
        .await
        .map_err(|error| PsnError::InvalidResponse(error.to_string()))
}

fn parse_npsso(value: &str) -> Result<String, PsnError> {
    let value = value.trim();
    let token = if value.starts_with('{') {
        serde_json::from_str::<serde_json::Value>(value)
            .ok()
            .and_then(|json| json.get("npsso")?.as_str().map(str::to_owned))
            .ok_or_else(|| {
                PsnError::Authentication("the NPSSO JSON does not contain an npsso value".into())
            })?
    } else {
        value.to_owned()
    };
    if !(16..=256).contains(&token.len()) || token.chars().any(char::is_whitespace) {
        return Err(PsnError::Authentication(
            "the NPSSO credential has an invalid format".into(),
        ));
    }
    Ok(token)
}

fn access_code(location: &str) -> Result<String, PsnError> {
    let url = reqwest::Url::parse(location)
        .map_err(|_| PsnError::Authentication("the authorization redirect was invalid".into()))?;
    url.query_pairs()
        .find_map(|(key, value)| (key == "code").then(|| value.into_owned()))
        .filter(|code| !code.is_empty())
        .ok_or_else(|| PsnError::Authentication("the NPSSO credential was rejected".into()))
}

fn expiry(expires_in: u64) -> Instant {
    Instant::now() + Duration::from_secs(expires_in.max(60))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_raw_and_json_wrapped_npsso_credentials() {
        assert_eq!(
            parse_npsso("0123456789abcdef0123456789abcdef").unwrap(),
            "0123456789abcdef0123456789abcdef"
        );
        assert_eq!(
            parse_npsso(r#"{"npsso":"0123456789abcdef0123456789abcdef"}"#).unwrap(),
            "0123456789abcdef0123456789abcdef"
        );
    }

    #[test]
    fn rejects_short_or_whitespace_bearing_credentials() {
        assert!(parse_npsso("short").is_err());
        assert!(parse_npsso("0123456789abcdef bad").is_err());
    }

    #[test]
    fn extracts_and_decodes_the_authorization_code() {
        assert_eq!(
            access_code("com.scee.psxandroid.scecompcall://redirect/?code=v3.test%2Bcode").unwrap(),
            "v3.test+code"
        );
        assert!(access_code("com.scee.psxandroid.scecompcall://redirect/").is_err());
    }
}
