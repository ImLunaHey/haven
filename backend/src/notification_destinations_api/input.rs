use crate::{
    config::{BrrrConfig, NotificationProviderConfig, NotificationProviderKind},
    domain::{NotificationDestinationKind, UpsertNotificationDestinationInput},
};

use super::{ApiError, unprocessable};

pub(super) fn validate_identity(
    id: &str,
    kind: NotificationDestinationKind,
) -> Result<(), ApiError> {
    if !safe_id(id) {
        return Err(unprocessable(
            "Destination names may contain letters, numbers, dashes, and underscores.",
        ));
    }
    if id.eq_ignore_ascii_case("brrr") && kind != NotificationDestinationKind::Brrr {
        return Err(unprocessable("The destination name brrr is reserved."));
    }
    if kind == NotificationDestinationKind::Brrr && !id.eq_ignore_ascii_case("brrr") {
        return Err(unprocessable("The brrr destination uses the name brrr."));
    }
    Ok(())
}

pub(super) fn apply_brrr(config: &mut BrrrConfig, input: UpsertNotificationDestinationInput) {
    config.enabled = input.enabled;
    replace_secret(&mut config.webhook_key, input.token);
}

pub(super) fn upsert_provider(
    providers: &mut Vec<NotificationProviderConfig>,
    id: &str,
    input: UpsertNotificationDestinationInput,
) -> Result<(), ApiError> {
    let position = providers
        .iter()
        .position(|provider| provider.id.eq_ignore_ascii_case(id));
    let existing = position.map(|index| &providers[index]);
    let provider = apply_input(id, input, existing)?;
    if let Some(index) = position {
        providers[index] = provider;
    } else {
        providers.push(provider);
    }
    Ok(())
}

fn apply_input(
    id: &str,
    input: UpsertNotificationDestinationInput,
    existing: Option<&NotificationProviderConfig>,
) -> Result<NotificationProviderConfig, ApiError> {
    let kind = provider_kind(input.kind)?;
    if !editable_kind(kind) {
        return Err(unprocessable(
            "This destination remains managed in haven.toml.",
        ));
    }
    let mut provider = existing
        .filter(|provider| provider.kind == kind)
        .cloned()
        .unwrap_or_default();
    provider.id = id.to_owned();
    provider.enabled = input.enabled;
    provider.kind = kind;
    apply_managed_fields(&mut provider, input);
    Ok(provider)
}

fn apply_managed_fields(
    provider: &mut NotificationProviderConfig,
    input: UpsertNotificationDestinationInput,
) {
    match provider.kind {
        NotificationProviderKind::Discord => {
            replace_secret(&mut provider.base_url, input.base_url);
            clear_except(provider, &["base_url"]);
        }
        NotificationProviderKind::Ntfy => {
            provider.base_url = normalized(input.base_url)
                .unwrap_or_else(|| super::snapshot::default_ntfy_base(&provider.base_url).into());
            replace_secret(&mut provider.token, input.token);
            provider.topic = normalized(input.topic).unwrap_or_default();
            clear_except(provider, &["base_url", "token", "topic"]);
        }
        NotificationProviderKind::TelegramBot => {
            replace_secret(&mut provider.token, input.token);
            provider.recipient = normalized(input.recipient).unwrap_or_default();
            clear_except(provider, &["token", "recipient"]);
        }
        NotificationProviderKind::Pushover => {
            replace_secret(&mut provider.token, input.token);
            replace_secret(&mut provider.secret, input.secret);
            clear_except(provider, &["token", "secret"]);
        }
        _ => {}
    }
}

fn clear_except(provider: &mut NotificationProviderConfig, kept: &[&str]) {
    for (name, field) in [
        ("base_url", &mut provider.base_url),
        ("token", &mut provider.token),
        ("secret", &mut provider.secret),
        ("sender", &mut provider.sender),
        ("recipient", &mut provider.recipient),
        ("topic", &mut provider.topic),
    ] {
        if !kept.contains(&name) {
            field.clear();
        }
    }
}

fn replace_secret(target: &mut String, replacement: Option<String>) {
    if let Some(value) = replacement {
        *target = value.trim().to_owned();
    }
}

fn normalized(value: Option<String>) -> Option<String> {
    value.map(|value| value.trim().to_owned())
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

fn provider_kind(kind: NotificationDestinationKind) -> Result<NotificationProviderKind, ApiError> {
    use NotificationDestinationKind::*;
    match kind {
        Brrr => Err(unprocessable("brrr is managed as its own destination.")),
        Discord => Ok(NotificationProviderKind::Discord),
        Slack => Ok(NotificationProviderKind::Slack),
        TelegramBot => Ok(NotificationProviderKind::TelegramBot),
        Pushover => Ok(NotificationProviderKind::Pushover),
        Pushbullet => Ok(NotificationProviderKind::Pushbullet),
        Ntfy => Ok(NotificationProviderKind::Ntfy),
        Apprise => Ok(NotificationProviderKind::Apprise),
        Mailgun => Ok(NotificationProviderKind::Mailgun),
        Sendgrid => Ok(NotificationProviderKind::Sendgrid),
        TwilioSms => Ok(NotificationProviderKind::TwilioSms),
        ClicksendSms => Ok(NotificationProviderKind::ClicksendSms),
        Simplepush => Ok(NotificationProviderKind::Simplepush),
        Pushsafer => Ok(NotificationProviderKind::Pushsafer),
        SignalMessenger => Ok(NotificationProviderKind::SignalMessenger),
        Matrix => Ok(NotificationProviderKind::Matrix),
        Mastodon => Ok(NotificationProviderKind::Mastodon),
        Prowl => Ok(NotificationProviderKind::Prowl),
        Join => Ok(NotificationProviderKind::Join),
    }
}

fn safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "_-".contains(character))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omitted_credentials_preserve_existing_secrets() {
        let existing = NotificationProviderConfig {
            id: "telegram".into(),
            kind: NotificationProviderKind::TelegramBot,
            token: "existing-token".into(),
            recipient: "old-chat".into(),
            ..NotificationProviderConfig::default()
        };
        let input = UpsertNotificationDestinationInput {
            enabled: true,
            kind: NotificationDestinationKind::TelegramBot,
            base_url: None,
            token: None,
            secret: None,
            recipient: Some("new-chat".into()),
            topic: None,
        };
        let updated = apply_input("telegram", input, Some(&existing)).unwrap();
        assert_eq!(updated.token, "existing-token");
        assert_eq!(updated.recipient, "new-chat");
    }

    #[test]
    fn brrr_identity_cannot_collide_with_provider_routes() {
        assert!(validate_identity("brrr", NotificationDestinationKind::Discord).is_err());
        assert!(validate_identity("phone", NotificationDestinationKind::Brrr).is_err());
        assert!(validate_identity("brrr", NotificationDestinationKind::Brrr).is_ok());
    }
}
