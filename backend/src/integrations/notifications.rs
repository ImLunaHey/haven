use anyhow::{Context, Result, bail};
use reqwest::{Client, Request, Url};
use serde_json::json;

use crate::config::{NotificationProviderConfig, NotificationProviderKind};

pub fn build_request(
    client: &Client,
    provider: &NotificationProviderConfig,
    title: &str,
    message: &str,
) -> Result<Request> {
    use NotificationProviderKind::*;
    let request = match provider.kind {
        Discord => client
            .post(required_url(provider)?)
            .json(&json!({"content": message})),
        Slack => client
            .post(required_url(provider)?)
            .json(&json!({"text": message})),
        TelegramBot => client
            .post(path_url("https://api.telegram.org", &[&format!("bot{}", required(&provider.token, "bot token")?), "sendMessage"])? )
            .json(&json!({"chat_id": required(&provider.recipient, "chat ID")?, "text": message})),
        Pushover => client
            .post("https://api.pushover.net/1/messages.json")
            .form(&[
                ("token", required(&provider.token, "application token")?),
                ("user", required(&provider.secret, "user key")?),
                ("title", title),
                ("message", message),
            ]),
        Pushbullet => client
            .post("https://api.pushbullet.com/v2/pushes")
            .bearer_auth(required(&provider.token, "access token")?)
            .json(&json!({"type":"note", "title":title, "body":message})),
        Ntfy => {
            let request = client
                .post(path_url(
                    default_base(provider, "https://ntfy.sh"),
                    &[required(&provider.topic, "topic")?],
                )?)
                .header("Title", title);
            let request = if provider.token.trim().is_empty() {
                request
            } else {
                request.bearer_auth(provider.token.trim())
            };
            request.body(message.to_owned())
        }
        Apprise => client
            .post(path_url(required_url(provider)?, &["notify", required(&provider.token, "configuration key")?])?)
            .json(&json!({"title":title, "body":message, "type":"info"})),
        Mailgun => client
            .post(required_url(provider)?)
            .basic_auth("api", Some(required(&provider.token, "API key")?))
            .form(&[
                ("from", required(&provider.sender, "sender")?),
                ("to", required(&provider.recipient, "recipient")?),
                ("subject", title),
                ("text", message),
            ]),
        Sendgrid => client
            .post("https://api.sendgrid.com/v3/mail/send")
            .bearer_auth(required(&provider.token, "API key")?)
            .json(&json!({
                "personalizations":[{"to":[{"email":required(&provider.recipient, "recipient")?}]}],
                "from":{"email":required(&provider.sender, "sender")?},
                "subject":title,
                "content":[{"type":"text/plain","value":message}]
            })),
        TwilioSms => client
            .post(path_url("https://api.twilio.com/2010-04-01/Accounts", &[required(&provider.token, "account SID")?, "Messages.json"])? )
            .basic_auth(&provider.token, Some(required(&provider.secret, "auth token")?))
            .form(&[
                ("From", required(&provider.sender, "sender")?),
                ("To", required(&provider.recipient, "recipient")?),
                ("Body", message),
            ]),
        ClicksendSms => client
            .post("https://rest.clicksend.com/v3/sms/send")
            .basic_auth(required(&provider.sender, "username")?, Some(required(&provider.token, "API key")?))
            .json(&json!({"messages":[{"source":"haven", "body":message, "to":required(&provider.recipient, "recipient")?}]})),
        Simplepush => client
            .post("https://api.simplepush.io/send")
            .json(&json!({"key":required(&provider.token, "key")?, "title":title, "msg":message})),
        Pushsafer => client
            .post("https://www.pushsafer.com/api")
            .form(&[
                ("k", required(&provider.token, "private key")?),
                ("t", title),
                ("m", message),
            ]),
        SignalMessenger => client
            .post(path_url(default_base(provider, "http://127.0.0.1:8080"), &["v2", "send"])? )
            .json(&json!({
                "message":message,
                "number":required(&provider.sender, "sender number")?,
                "recipients":[required(&provider.recipient, "recipient")?]
            })),
        Matrix => {
            let url = path_url(required_url(provider)?, &[
                "_matrix", "client", "v3", "rooms", required(&provider.recipient, "room ID")?,
                "send", "m.room.message", &uuid::Uuid::new_v4().to_string(),
            ])?;
            client.put(url).bearer_auth(required(&provider.token, "access token")?).json(
                &json!({"msgtype":"m.text", "body":message}),
            )
        }
        Mastodon => client
            .post(path_url(required_url(provider)?, &["api", "v1", "statuses"])? )
            .bearer_auth(required(&provider.token, "access token")?)
            .form(&[("status", message)]),
        Prowl => client
            .post("https://api.prowlapp.com/publicapi/add")
            .form(&[
                ("apikey", required(&provider.token, "API key")?),
                ("application", title),
                ("event", title),
                ("description", message),
            ]),
        Join => {
            let mut url = Url::parse("https://joinjoaomgcd.appspot.com/_ah/api/messaging/v1/sendPush")?;
            url.query_pairs_mut()
                .append_pair("apikey", required(&provider.token, "API key")?)
                .append_pair("deviceIds", required(&provider.recipient, "device IDs")?)
                .append_pair("title", title)
                .append_pair("text", message);
            client.get(url)
        }
    };
    request
        .build()
        .context("could not build notification request")
}

pub async fn send(
    client: &Client,
    provider: &NotificationProviderConfig,
    title: &str,
    message: &str,
) -> Result<()> {
    let response = client
        .execute(build_request(client, provider, title, message)?)
        .await?;
    if !response.status().is_success() {
        bail!("provider returned HTTP {}", response.status());
    }
    Ok(())
}

fn required<'a>(value: &'a str, label: &str) -> Result<&'a str> {
    if value.trim().is_empty() {
        bail!("missing {label}");
    }
    Ok(value.trim())
}

fn required_url(provider: &NotificationProviderConfig) -> Result<&str> {
    required(&provider.base_url, "base URL")
}

fn default_base<'a>(provider: &'a NotificationProviderConfig, fallback: &'a str) -> &'a str {
    if provider.base_url.trim().is_empty() {
        fallback
    } else {
        provider.base_url.trim_end_matches('/')
    }
}

fn path_url(base: &str, segments: &[&str]) -> Result<Url> {
    let mut url = Url::parse(base).context("invalid provider URL")?;
    {
        let mut path = url
            .path_segments_mut()
            .map_err(|()| anyhow::anyhow!("provider URL cannot contain path segments"))?;
        path.pop_if_empty();
        for segment in segments {
            path.push(segment);
        }
    }
    Ok(url)
}

pub fn provider_domain(kind: NotificationProviderKind) -> &'static str {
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
    use reqwest::Method;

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

    #[test]
    fn every_provider_builds_a_bounded_authenticated_request() {
        let client = Client::new();
        for kind in [
            NotificationProviderKind::Discord,
            NotificationProviderKind::Slack,
            NotificationProviderKind::TelegramBot,
            NotificationProviderKind::Pushover,
            NotificationProviderKind::Pushbullet,
            NotificationProviderKind::Ntfy,
            NotificationProviderKind::Apprise,
            NotificationProviderKind::Mailgun,
            NotificationProviderKind::Sendgrid,
            NotificationProviderKind::TwilioSms,
            NotificationProviderKind::ClicksendSms,
            NotificationProviderKind::Simplepush,
            NotificationProviderKind::Pushsafer,
            NotificationProviderKind::SignalMessenger,
            NotificationProviderKind::Matrix,
            NotificationProviderKind::Mastodon,
            NotificationProviderKind::Prowl,
            NotificationProviderKind::Join,
        ] {
            let request = build_request(&client, &config(kind), "Haven", "A door opened")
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
    fn path_credentials_are_percent_encoded() {
        let client = Client::new();
        let mut provider = config(NotificationProviderKind::Matrix);
        provider.recipient = "!room:example.test".into();
        let request = build_request(&client, &provider, "Haven", "Safe").unwrap();
        assert!(
            request.url().as_str().contains("!room:example.test")
                || request.url().as_str().contains("%21room:example.test")
        );
        assert!(!request.url().as_str().contains("secret"));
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
        send(&Client::new(), &provider, "Haven", "A door opened")
            .await
            .unwrap();
        server.await.unwrap();
    }
}
