use std::collections::HashMap;

use crate::{HueBridgeSettingsInput, config};

pub(crate) fn apply(
    config: &mut config::HueConfig,
    enabled: bool,
    poll_seconds: u64,
    reconnect_seconds: u64,
    timeout_seconds: u64,
    bridges: Vec<HueBridgeSettingsInput>,
) {
    let secrets = config
        .bridges
        .iter()
        .map(|bridge| {
            (
                bridge.id.clone(),
                (bridge.app_key.clone(), bridge.client_key.clone()),
            )
        })
        .collect::<HashMap<_, _>>();
    config.enabled = enabled;
    config.poll_seconds = poll_seconds;
    config.reconnect_seconds = reconnect_seconds;
    config.timeout_seconds = timeout_seconds;
    config.bridges = bridges
        .into_iter()
        .map(|bridge| bridge_config(bridge, &secrets))
        .collect();
}

fn bridge_config(
    bridge: HueBridgeSettingsInput,
    secrets: &HashMap<String, (String, String)>,
) -> config::HueBridgeConfig {
    let saved = secrets.get(&bridge.id);
    config::HueBridgeConfig {
        app_key: bridge
            .app_key
            .unwrap_or_else(|| saved.map(|keys| keys.0.clone()).unwrap_or_default()),
        client_key: bridge
            .client_key
            .unwrap_or_else(|| saved.map(|keys| keys.1.clone()).unwrap_or_default()),
        id: bridge.id.trim().into(),
        name: bridge.name.trim().into(),
        base_url: bridge.base_url.trim().trim_end_matches('/').into(),
        verify_tls: bridge.verify_tls,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_preserves_omitted_registration_keys() {
        let mut config = config::HueConfig {
            bridges: vec![config::HueBridgeConfig {
                id: "home".into(),
                app_key: "app".into(),
                client_key: "client".into(),
                ..config::HueBridgeConfig::default()
            }],
            ..config::HueConfig::default()
        };
        apply(
            &mut config,
            true,
            60,
            5,
            10,
            vec![HueBridgeSettingsInput {
                id: "home".into(),
                name: "Home bridge".into(),
                base_url: "https://10.0.0.30/".into(),
                app_key: None,
                client_key: None,
                verify_tls: false,
            }],
        );
        assert_eq!(config.bridges[0].app_key, "app");
        assert_eq!(config.bridges[0].client_key, "client");
        assert_eq!(config.bridges[0].base_url, "https://10.0.0.30");
    }
}
