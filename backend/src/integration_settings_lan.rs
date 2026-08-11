use crate::{
    Config, UpdateIntegrationSettingsInput, integration_settings_google_cast,
    integration_settings_upnp,
};

pub(crate) fn apply(config: &mut Config, input: &UpdateIntegrationSettingsInput) {
    match input {
        UpdateIntegrationSettingsInput::GoogleCast {
            enabled,
            scan_seconds,
            search_seconds,
        } => integration_settings_google_cast::apply(
            &mut config.google_cast,
            *enabled,
            *scan_seconds,
            *search_seconds,
        ),
        UpdateIntegrationSettingsInput::Upnp {
            enabled,
            scan_seconds,
            search_seconds,
            timeout_seconds,
        } => integration_settings_upnp::apply(
            &mut config.upnp,
            *enabled,
            *scan_seconds,
            *search_seconds,
            *timeout_seconds,
        ),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_cast_settings_to_the_native_lan_config() {
        let mut config = Config::default();
        apply(
            &mut config,
            &UpdateIntegrationSettingsInput::GoogleCast {
                enabled: true,
                scan_seconds: 45,
                search_seconds: 4,
            },
        );
        assert_eq!(config.google_cast.scan_seconds, 45);
    }
}
