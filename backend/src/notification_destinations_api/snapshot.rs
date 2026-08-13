use crate::{
    config::{self, NotificationProviderConfig, NotificationProviderKind, route_complete},
    domain::{
        NotificationDestination, NotificationDestinationKind, NotificationDestinations,
        NotificationFeature,
    },
};

pub(super) fn snapshot(config: &config::Config, writable: bool) -> NotificationDestinations {
    let mut destinations = vec![brrr_snapshot(config)];
    destinations.extend(config.notifications.providers.iter().map(provider_snapshot));
    NotificationDestinations {
        config_writable: writable,
        destinations,
    }
}

fn brrr_snapshot(config: &config::Config) -> NotificationDestination {
    let brrr = &config.notifications.brrr;
    NotificationDestination {
        id: "brrr".into(),
        enabled: brrr.enabled,
        kind: NotificationDestinationKind::Brrr,
        configured: !brrr.webhook_key.trim().is_empty(),
        editable: true,
        features: rich_features(true),
        base_url: None,
        recipient: None,
        topic: None,
    }
}

fn provider_snapshot(provider: &NotificationProviderConfig) -> NotificationDestination {
    NotificationDestination {
        id: provider.id.clone(),
        enabled: provider.enabled,
        kind: provider.kind.into(),
        configured: route_complete(provider),
        editable: editable_kind(provider.kind),
        features: provider_features(provider.kind),
        base_url: (provider.kind == NotificationProviderKind::Ntfy)
            .then(|| default_ntfy_base(&provider.base_url).to_owned()),
        recipient: (provider.kind == NotificationProviderKind::TelegramBot)
            .then(|| provider.recipient.clone()),
        topic: (provider.kind == NotificationProviderKind::Ntfy).then(|| provider.topic.clone()),
    }
}

pub(super) fn default_ntfy_base(value: &str) -> &str {
    if value.trim().is_empty() {
        "https://ntfy.sh"
    } else {
        value.trim()
    }
}

fn editable_kind(kind: NotificationProviderKind) -> bool {
    matches!(
        kind,
        NotificationProviderKind::Discord
            | NotificationProviderKind::Ntfy
            | NotificationProviderKind::TelegramBot
            | NotificationProviderKind::Pushover
    )
}

fn provider_features(kind: NotificationProviderKind) -> Vec<NotificationFeature> {
    let native_sound = matches!(
        kind,
        NotificationProviderKind::Pushover | NotificationProviderKind::Pushsafer
    );
    rich_features(native_sound)
}

fn rich_features(native_sound: bool) -> Vec<NotificationFeature> {
    let mut features = vec![
        NotificationFeature::Title,
        NotificationFeature::Priority,
        NotificationFeature::Expiry,
        NotificationFeature::ReliableDelivery,
    ];
    if native_sound {
        features.push(NotificationFeature::Sound);
    }
    features
}

impl From<NotificationProviderKind> for NotificationDestinationKind {
    fn from(value: NotificationProviderKind) -> Self {
        use NotificationProviderKind::*;
        match value {
            Discord => Self::Discord,
            Slack => Self::Slack,
            TelegramBot => Self::TelegramBot,
            Pushover => Self::Pushover,
            Pushbullet => Self::Pushbullet,
            Ntfy => Self::Ntfy,
            Apprise => Self::Apprise,
            Mailgun => Self::Mailgun,
            Sendgrid => Self::Sendgrid,
            TwilioSms => Self::TwilioSms,
            ClicksendSms => Self::ClicksendSms,
            Simplepush => Self::Simplepush,
            Pushsafer => Self::Pushsafer,
            SignalMessenger => Self::SignalMessenger,
            Matrix => Self::Matrix,
            Mastodon => Self::Mastodon,
            Prowl => Self::Prowl,
            Join => Self::Join,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshots_merge_brrr_without_returning_credentials() {
        let mut config = config::Config::default();
        config.notifications.brrr.webhook_key = "br_private".into();
        config
            .notifications
            .providers
            .push(NotificationProviderConfig {
                id: "family-chat".into(),
                enabled: true,
                kind: NotificationProviderKind::Discord,
                base_url: "https://discord.example.test/private-token".into(),
                token: "private-token".into(),
                ..NotificationProviderConfig::default()
            });
        let snapshot = snapshot(&config, true);
        let json = serde_json::to_string(&snapshot).unwrap();
        assert_eq!(
            snapshot.destinations[0].kind,
            NotificationDestinationKind::Brrr
        );
        assert!(
            snapshot.destinations[0]
                .features
                .contains(&NotificationFeature::Sound)
        );
        assert!(!json.contains("private-token") && !json.contains("br_private"));
    }

    #[test]
    fn every_provider_advertises_the_shared_rich_envelope() {
        for kind in all_provider_kinds() {
            let features = provider_features(kind);
            assert!(features.contains(&NotificationFeature::Title));
            assert!(features.contains(&NotificationFeature::Priority));
            assert!(features.contains(&NotificationFeature::Expiry));
            assert!(features.contains(&NotificationFeature::ReliableDelivery));
        }
    }

    fn all_provider_kinds() -> [NotificationProviderKind; 18] {
        use NotificationProviderKind::*;
        [
            Discord,
            Slack,
            TelegramBot,
            Pushover,
            Pushbullet,
            Ntfy,
            Apprise,
            Mailgun,
            Sendgrid,
            TwilioSms,
            ClicksendSms,
            Simplepush,
            Pushsafer,
            SignalMessenger,
            Matrix,
            Mastodon,
            Prowl,
            Join,
        ]
    }
}
