use anyhow::{Result, bail};
use reqwest::{Client, Request};

use crate::{
    config::{NotificationProviderConfig, NotificationProviderKind},
    domain::DeliveryNotification,
};

mod chat;
mod helpers;
mod messaging;
mod push;

pub(crate) fn build_request(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<Request> {
    use NotificationProviderKind::*;
    let builder = match provider.kind {
        Discord => chat::discord(client, provider, notification)?,
        Slack => chat::slack(client, provider, notification)?,
        TelegramBot => chat::telegram(client, provider, notification)?,
        SignalMessenger => chat::signal(client, provider, notification)?,
        Matrix => chat::matrix(client, provider, notification)?,
        Mastodon => chat::mastodon(client, provider, notification)?,
        Pushover => push::pushover(client, provider, notification)?,
        Pushbullet => push::pushbullet(client, provider, notification)?,
        Ntfy => push::ntfy(client, provider, notification)?,
        Apprise => push::apprise(client, provider, notification)?,
        Simplepush => push::simplepush(client, provider, notification)?,
        Pushsafer => push::pushsafer(client, provider, notification)?,
        Prowl => push::prowl(client, provider, notification)?,
        Join => push::join(client, provider, notification)?,
        Mailgun => messaging::mailgun(client, provider, notification)?,
        Sendgrid => messaging::sendgrid(client, provider, notification)?,
        TwilioSms => messaging::twilio(client, provider, notification)?,
        ClicksendSms => messaging::clicksend(client, provider, notification)?,
    };
    builder
        .build()
        .map_err(|error| anyhow::anyhow!("could not build notification request: {error}"))
}

pub(crate) async fn send(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<()> {
    let mut last_error = "notification delivery failed".to_owned();
    for attempt in 1..=notification.max_attempts {
        let request = build_request(client, provider, notification)?;
        match client.execute(request).await {
            Ok(response) if response.status().is_success() => return Ok(()),
            Ok(response) => {
                let status = response.status();
                last_error = format!("provider returned HTTP {status}");
                if status.is_client_error() && status.as_u16() != 408 && status.as_u16() != 429 {
                    break;
                }
            }
            Err(_) => last_error = "notification request failed".into(),
        }
        wait_before_retry(notification, attempt).await;
    }
    bail!(last_error)
}

async fn wait_before_retry(notification: &DeliveryNotification, attempt: u8) {
    if attempt >= notification.max_attempts || chrono::Utc::now() >= notification.expires_at {
        return;
    }
    let delay = notification
        .retry_seconds
        .saturating_mul(2_u64.pow(u32::from(attempt - 1)));
    tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
}

pub(crate) fn provider_domain(kind: NotificationProviderKind) -> &'static str {
    use NotificationProviderKind::*;
    match kind {
        Discord => "discord",
        Slack => "slack",
        TelegramBot => "telegram_bot",
        Pushover => "pushover",
        Pushbullet => "pushbullet",
        Ntfy => "ntfy",
        Apprise => "apprise",
        Mailgun => "mailgun",
        Sendgrid => "sendgrid",
        TwilioSms => "twilio_sms",
        ClicksendSms => "clicksend_sms",
        Simplepush => "simplepush",
        Pushsafer => "pushsafer",
        SignalMessenger => "signal_messenger",
        Matrix => "matrix",
        Mastodon => "mastodon",
        Prowl => "prowl",
        Join => "joaoapps_join",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::NotificationPriority;
    use chrono::{Duration, Utc};
    use reqwest::Method;

    #[test]
    fn every_provider_builds_a_bounded_authenticated_request() {
        let client = Client::new();
        for kind in all_provider_kinds() {
            let request = build_request(
                &client,
                &config(kind),
                &notification(NotificationPriority::High),
            )
            .unwrap_or_else(|error| panic!("{} failed: {error}", provider_domain(kind)));
            assert!(matches!(
                *request.method(),
                Method::GET | Method::POST | Method::PUT
            ));
            assert!(request.url().has_host());
            assert!(request.body().is_some() || request.method() == Method::GET);
        }
    }

    #[test]
    fn rich_priority_is_translated_for_native_and_plain_transports() {
        let client = Client::new();
        let critical = notification(NotificationPriority::Critical);
        let discord = build_request(
            &client,
            &config(NotificationProviderKind::Discord),
            &critical,
        )
        .unwrap();
        let body = request_body(&discord);
        assert!(body.contains("embeds") && body.contains("14427686"));
        let ntfy =
            build_request(&client, &config(NotificationProviderKind::Ntfy), &critical).unwrap();
        assert_eq!(ntfy.headers().get("Priority").unwrap(), "max");
        let pushover = build_request(
            &client,
            &config(NotificationProviderKind::Pushover),
            &critical,
        )
        .unwrap();
        let body = request_body(&pushover);
        assert!(body.contains("priority=2") && body.contains("retry=") && body.contains("expire="));
        let twilio = build_request(
            &client,
            &config(NotificationProviderKind::TwilioSms),
            &critical,
        )
        .unwrap();
        assert!(request_body(&twilio).contains("%5BCritical%5D"));
    }

    #[tokio::test]
    async fn provider_send_executes_the_built_request() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = vec![0_u8; 2_048];
            let length = stream.read(&mut request).await.unwrap();
            let request = String::from_utf8_lossy(&request[..length]);
            assert!(request.starts_with("POST /hook HTTP/1.1"));
            assert!(request.contains("A door opened"));
            stream
                .write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n")
                .await
                .unwrap();
        });
        let mut provider = config(NotificationProviderKind::Discord);
        provider.base_url = format!("http://{address}/hook");
        send(
            &Client::new(),
            &provider,
            &notification(NotificationPriority::Critical),
        )
        .await
        .unwrap();
        server.await.unwrap();
    }

    fn config(kind: NotificationProviderKind) -> NotificationProviderConfig {
        NotificationProviderConfig {
            id: "test".into(),
            enabled: true,
            kind,
            base_url: "https://notify.example.test/root".into(),
            token: "token".into(),
            secret: "secret".into(),
            sender: "sender@example.test".into(),
            recipient: "recipient@example.test".into(),
            topic: "home".into(),
        }
    }

    fn notification(priority: NotificationPriority) -> DeliveryNotification {
        DeliveryNotification {
            title: "Haven".into(),
            message: "A door opened".into(),
            priority,
            sound: "default".into(),
            critical_volume: 1.0,
            expires_at: Utc::now() + Duration::minutes(15),
            max_attempts: 1,
            retry_seconds: 1,
        }
    }

    fn request_body(request: &Request) -> String {
        String::from_utf8(request.body().unwrap().as_bytes().unwrap().to_vec()).unwrap()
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
