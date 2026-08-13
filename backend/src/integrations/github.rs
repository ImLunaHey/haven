use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

const API_ROOT: &str = "https://api.github.com";
const API_VERSION: &str = "2026-03-10";
const MAX_RESPONSE_BYTES: usize = 1_048_576;

#[derive(Debug, Deserialize)]
struct Repository {
    full_name: String,
    private: bool,
    archived: bool,
    disabled: bool,
    visibility: String,
    default_branch: String,
    open_issues_count: u64,
    stargazers_count: u64,
    forks_count: u64,
    subscribers_count: u64,
    size: u64,
    pushed_at: Option<String>,
    updated_at: String,
    language: Option<String>,
    license: Option<License>,
}

#[derive(Debug, Deserialize)]
struct License {
    spdx_id: String,
}

pub async fn fetch(
    client: &reqwest::Client,
    owner: &str,
    repository: &str,
    token: &str,
) -> Result<Vec<ObservedCapability>> {
    let endpoint = format!("{API_ROOT}/repos/{owner}/{repository}");
    fetch_from(client, &endpoint, token).await
}

async fn fetch_from(
    client: &reqwest::Client,
    endpoint: &str,
    token: &str,
) -> Result<Vec<ObservedCapability>> {
    let mut request = client
        .get(endpoint)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", API_VERSION);
    if !token.trim().is_empty() {
        request = request.bearer_auth(token.trim());
    }
    let response = request
        .send()
        .await
        .context("GitHub repository request failed")?
        .error_for_status()
        .context("GitHub repository API returned an error response")?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        bail!("GitHub repository response exceeded {MAX_RESPONSE_BYTES} bytes");
    }
    let bytes = response
        .bytes()
        .await
        .context("could not read GitHub repository response")?;
    ensure!(
        bytes.len() <= MAX_RESPONSE_BYTES,
        "GitHub repository response exceeded {MAX_RESPONSE_BYTES} bytes"
    );
    parse(&bytes)
}

fn parse(bytes: &[u8]) -> Result<Vec<ObservedCapability>> {
    let repository: Repository =
        serde_json::from_slice(bytes).context("invalid GitHub repository response")?;
    ensure!(
        repository.full_name.split_once('/').is_some(),
        "GitHub repository response has an invalid identity"
    );
    let mut observations = base_observations(&repository);
    optional_observations(&mut observations, &repository);
    Ok(observations)
}

fn base_observations(repository: &Repository) -> Vec<ObservedCapability> {
    vec![
        boolean("API connected", CapabilityKind::Connectivity, true),
        text("Repository", CapabilityKind::Text, &repository.full_name),
        enumeration("Visibility", &repository.visibility),
        text(
            "Default branch",
            CapabilityKind::Text,
            &repository.default_branch,
        ),
        count(
            "Open issues and pull requests",
            repository.open_issues_count,
        ),
        count("Stars", repository.stargazers_count),
        count("Forks", repository.forks_count),
        count("Subscribers", repository.subscribers_count),
        number(
            "Repository size",
            CapabilityKind::DataSize,
            repository.size as f64,
            Some("KiB"),
        ),
        boolean(
            "Private repository",
            CapabilityKind::GenericBoolean,
            repository.private,
        ),
        boolean(
            "Archived",
            CapabilityKind::GenericBoolean,
            repository.archived,
        ),
        boolean(
            "Disabled",
            CapabilityKind::GenericBoolean,
            repository.disabled,
        ),
        boolean(
            "Repository problem",
            CapabilityKind::Problem,
            repository.archived || repository.disabled,
        ),
        text(
            "Last updated",
            CapabilityKind::Timestamp,
            &repository.updated_at,
        ),
    ]
}

fn optional_observations(output: &mut Vec<ObservedCapability>, repository: &Repository) {
    if let Some(value) = repository
        .pushed_at
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        output.push(text("Last push", CapabilityKind::Timestamp, value));
    }
    if let Some(value) = repository
        .language
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        output.push(text("Primary language", CapabilityKind::Text, value));
    }
    if let Some(value) = repository
        .license
        .as_ref()
        .map(|license| license.spdx_id.trim())
        .filter(|value| !value.is_empty() && *value != "NOASSERTION")
    {
        output.push(text("License", CapabilityKind::Text, value));
    }
}

fn count(name: &str, value: u64) -> ObservedCapability {
    number(name, CapabilityKind::Count, value as f64, None)
}

fn number(name: &str, kind: CapabilityKind, value: f64, unit: Option<&str>) -> ObservedCapability {
    observation(name, kind, CapabilityValue::Number(value), unit)
}

fn boolean(name: &str, kind: CapabilityKind, value: bool) -> ObservedCapability {
    observation(name, kind, CapabilityValue::Boolean(value), None)
}

fn text(name: &str, kind: CapabilityKind, value: &str) -> ObservedCapability {
    observation(name, kind, CapabilityValue::Text(value.to_owned()), None)
}

fn enumeration(name: &str, value: &str) -> ObservedCapability {
    let mut item = text(name, CapabilityKind::Enumeration, value);
    item.options = vec!["public".into(), "private".into(), "internal".into()];
    item
}

fn observation(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<&str>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit: unit.map(str::to_owned),
        writable: false,
        options: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"full_name":"ImLunaHey/nixos-configs","private":false,"archived":false,"disabled":false,"visibility":"public","default_branch":"main","open_issues_count":4,"stargazers_count":8,"forks_count":2,"subscribers_count":3,"size":512,"pushed_at":"2026-08-08T11:19:11Z","updated_at":"2026-08-09T12:00:00Z","language":"Nix","license":{"spdx_id":"MIT"}}"#;

    #[test]
    fn parses_repository_state_into_read_only_capabilities() {
        let observations = parse(SAMPLE.as_bytes()).unwrap();
        assert_eq!(
            value(&observations, "Repository"),
            &CapabilityValue::Text("ImLunaHey/nixos-configs".into())
        );
        assert_eq!(
            value(&observations, "Open issues and pull requests"),
            &CapabilityValue::Number(4.0)
        );
        assert_eq!(
            value(&observations, "Repository problem"),
            &CapabilityValue::Boolean(false)
        );
        assert!(observations.iter().all(|observation| !observation.writable));
    }

    #[test]
    fn rejects_provider_payload_without_a_repository_identity() {
        let payload = SAMPLE.replace("ImLunaHey/nixos-configs", "invalid");
        assert!(parse(payload.as_bytes()).is_err());
    }

    #[tokio::test]
    async fn fetch_sends_provider_headers_and_optional_authentication() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = vec![0_u8; 4_096];
            let length = stream.read(&mut request).await.unwrap();
            let request = String::from_utf8_lossy(&request[..length]).to_ascii_lowercase();
            assert!(request.starts_with("get /repository http/1.1"));
            assert!(request.contains("accept: application/vnd.github+json"));
            assert!(request.contains("x-github-api-version: 2026-03-10"));
            assert!(request.contains("authorization: bearer private-token"));
            stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{SAMPLE}", SAMPLE.len()).as_bytes()).await.unwrap();
        });
        let result = fetch_from(
            &reqwest::Client::new(),
            &format!("http://{address}/repository"),
            "private-token",
        )
        .await
        .unwrap();
        assert_eq!(value(&result, "Stars"), &CapabilityValue::Number(8.0));
        server.await.unwrap();
    }

    fn value<'a>(observations: &'a [ObservedCapability], name: &str) -> &'a CapabilityValue {
        &observations
            .iter()
            .find(|observation| observation.name.as_deref() == Some(name))
            .unwrap()
            .value
    }
}
