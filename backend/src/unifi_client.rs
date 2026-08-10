use crate::{AppState, config::UnifiConfig};
use tokio::sync::Mutex;

#[derive(Clone)]
pub(crate) struct UnifiSession {
    config: UnifiConfig,
    client: reqwest::Client,
    base: String,
}

pub(crate) async fn shared_authenticated_client(
    state: &AppState,
    config: &UnifiConfig,
) -> anyhow::Result<(reqwest::Client, String)> {
    cached_authenticated_client(&state.unifi_session, config).await
}

async fn cached_authenticated_client(
    cache: &Mutex<Option<UnifiSession>>,
    config: &UnifiConfig,
) -> anyhow::Result<(reqwest::Client, String)> {
    let mut session = cache.lock().await;
    if let Some(current) = session.as_ref()
        && current.config == *config
    {
        return Ok((current.client.clone(), current.base.clone()));
    }
    let (client, base) = authenticated_client(config).await?;
    *session = Some(UnifiSession {
        config: config.clone(),
        client: client.clone(),
        base: base.clone(),
    });
    Ok((client, base))
}

pub(crate) async fn authenticated_client(
    config: &UnifiConfig,
) -> anyhow::Result<(reqwest::Client, String)> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .cookie_store(true)
        .danger_accept_invalid_certs(!config.verify_tls)
        .build()?;
    let base = config.base_url.trim_end_matches('/').to_owned();

    if !config.username.trim().is_empty() {
        authenticate(&client, &base, config).await?;
    }
    Ok((client, base))
}

async fn authenticate(
    client: &reqwest::Client,
    base: &str,
    config: &UnifiConfig,
) -> anyhow::Result<()> {
    let credentials = serde_json::json!({
        "username": config.username,
        "password": config.password,
        "remember": true
    });
    let primary = client
        .post(format!("{base}/api/auth/login"))
        .json(&credentials)
        .send()
        .await?;
    if !primary.status().is_success() {
        let legacy = client
            .post(format!("{base}/api/login"))
            .json(&credentials)
            .send()
            .await?;
        anyhow::ensure!(legacy.status().is_success(), "UniFi login was rejected");
    }
    Ok(())
}

pub(crate) async fn fetch_payload(
    client: &reqwest::Client,
    base: &str,
    config: &UnifiConfig,
    resource: &str,
) -> anyhow::Result<Vec<u8>> {
    let paths = [
        format!("/proxy/network/api/s/{}/stat/{resource}", config.site),
        format!("/api/s/{}/stat/{resource}", config.site),
    ];
    let mut last_error = None;
    for path in paths {
        let mut request = client
            .get(format!("{base}{path}"))
            .header(reqwest::header::ACCEPT, "application/json");
        if !config.api_key.trim().is_empty() {
            request = request.header("X-API-Key", config.api_key.trim());
        }
        match request.send().await {
            Ok(response) if response.status().is_success() => {
                return Ok(response.bytes().await?.to_vec());
            }
            Ok(response) => {
                last_error = Some(anyhow::anyhow!(
                    "UniFi {resource} statistics returned HTTP {}",
                    response.status(),
                ));
            }
            Err(error) => last_error = Some(error.into()),
        }
    }
    Err(last_error
        .unwrap_or_else(|| anyhow::anyhow!("UniFi {resource} statistics were unavailable")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, extract::State, http::StatusCode, routing::post};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[tokio::test]
    async fn session_cache_reuses_one_controller_login() {
        async fn login(State(logins): State<Arc<AtomicUsize>>) -> StatusCode {
            logins.fetch_add(1, Ordering::SeqCst);
            StatusCode::OK
        }

        let logins = Arc::new(AtomicUsize::new(0));
        let app = Router::new()
            .route("/api/auth/login", post(login))
            .with_state(logins.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("test listener");
        let address = listener.local_addr().expect("listener address");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("test server");
        });
        let config = UnifiConfig {
            enabled: true,
            base_url: format!("http://{address}"),
            username: "haven".into(),
            password: "secret".into(),
            verify_tls: true,
            ..UnifiConfig::default()
        };
        let cache = Mutex::new(None);

        cached_authenticated_client(&cache, &config)
            .await
            .expect("first session");
        cached_authenticated_client(&cache, &config)
            .await
            .expect("reused session");

        assert_eq!(logins.load(Ordering::SeqCst), 1);
    }
}
