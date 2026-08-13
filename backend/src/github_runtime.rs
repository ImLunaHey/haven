use std::time::{Duration, Instant};

use crate::{
    AppState,
    config::GithubConfig,
    integration_ingest::{ingest_availability, ingest_home_observations_with_metadata},
    integrations::github,
};

const PROTOCOL: &str = "github";

pub(crate) async fn github_adapter(state: AppState) {
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent(concat!(
            "Haven/",
            env!("CARGO_PKG_VERSION"),
            " (+https://github.com/imlunahey/home-automation)"
        ))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            tracing::error!(%error, "could not create GitHub client");
            *state.github_status.write().await = "error".into();
            return;
        }
    };
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().github.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            disable(&state, changed).await;
        } else if changed
            || last_poll
                .is_none_or(|last| last.elapsed() >= Duration::from_secs(config.poll_seconds))
        {
            if changed {
                clear_discovery(&state).await;
            }
            last_poll = Some(Instant::now());
            poll(&state, &client, &config).await;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn poll(state: &AppState, client: &reqwest::Client, config: &GithubConfig) {
    let owner = config.owner.trim();
    let repository = config.repository.trim();
    let address = format!(
        "github:{}/{}",
        owner.to_ascii_lowercase(),
        repository.to_ascii_lowercase()
    );
    match github::fetch(client, owner, repository, &config.token).await {
        Ok(observations) => {
            ingest_home_observations_with_metadata(
                state,
                &address,
                &format!("{owner}/{repository}"),
                PROTOCOL,
                None,
                Some("GitHub".into()),
                Some("Repository".into()),
                observations,
            )
            .await;
            *state.github_status.write().await = "connected".into();
        }
        Err(error) => {
            tracing::warn!(%error, repository = %format!("{owner}/{repository}"), "GitHub repository update failed; retaining the last sample");
            ingest_availability(state, &address, false, PROTOCOL).await;
            *state.github_status.write().await = "error".into();
        }
    }
}

async fn disable(state: &AppState, config_changed: bool) {
    *state.github_status.write().await = "disabled".into();
    if config_changed {
        clear_discovery(state).await;
    }
}

async fn clear_discovery(state: &AppState) {
    state
        .discoveries
        .write()
        .await
        .retain(|device| device.protocol != PROTOCOL);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_identity_is_case_insensitive_and_provider_native() {
        let owner = "ImLunaHey";
        let repository = "NixOS-Configs";
        assert_eq!(
            format!(
                "github:{}/{}",
                owner.to_ascii_lowercase(),
                repository.to_ascii_lowercase()
            ),
            "github:imlunahey/nixos-configs"
        );
        assert_eq!(PROTOCOL, "github");
    }
}
