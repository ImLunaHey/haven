use anyhow::Result;
use reqwest::{Client, RequestBuilder};
use serde_json::json;

use crate::{
    config::NotificationProviderConfig,
    domain::{DeliveryNotification, NotificationPriority},
};

use super::helpers::{decorated_title, default_base, path_url, plain_text, required, required_url};

pub(super) fn discord(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client.post(required_url(provider)?).json(&json!({
        "embeds":[{
            "title":notification.title,
            "description":notification.message,
            "color":discord_color(notification.priority)
        }],
        "allowed_mentions":{"parse":[]}
    })))
}

pub(super) fn slack(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client.post(required_url(provider)?).json(&json!({
        "text":plain_text(notification),
        "blocks":[
            {"type":"header","text":{"type":"plain_text","text":decorated_title(notification)}},
            {"type":"section","text":{"type":"plain_text","text":notification.message}}
        ]
    })))
}

pub(super) fn telegram(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    let bot = format!("bot{}", required(&provider.token, "bot token")?);
    Ok(client
        .post(path_url(
            "https://api.telegram.org",
            &[&bot, "sendMessage"],
        )?)
        .json(&json!({
            "chat_id":required(&provider.recipient, "chat ID")?,
            "text":plain_text(notification),
            "disable_notification":notification.priority == NotificationPriority::Low,
            "link_preview_options":{"is_disabled":true}
        })))
}

pub(super) fn signal(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client
        .post(path_url(
            default_base(provider, "http://127.0.0.1:8080"),
            &["v2", "send"],
        )?)
        .json(&json!({
            "message":plain_text(notification),
            "number":required(&provider.sender, "sender number")?,
            "recipients":[required(&provider.recipient, "recipient")?]
        })))
}

pub(super) fn matrix(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    let transaction_id = uuid::Uuid::new_v4().to_string();
    let url = path_url(
        required_url(provider)?,
        &[
            "_matrix",
            "client",
            "v3",
            "rooms",
            required(&provider.recipient, "room ID")?,
            "send",
            "m.room.message",
            &transaction_id,
        ],
    )?;
    Ok(client
        .put(url)
        .bearer_auth(required(&provider.token, "access token")?)
        .json(&json!({"msgtype":"m.text", "body":plain_text(notification)})))
}

pub(super) fn mastodon(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client
        .post(path_url(
            required_url(provider)?,
            &["api", "v1", "statuses"],
        )?)
        .bearer_auth(required(&provider.token, "access token")?)
        .form(&[("status", plain_text(notification))]))
}

fn discord_color(priority: NotificationPriority) -> u32 {
    match priority {
        NotificationPriority::Low => 0x64748b,
        NotificationPriority::Normal => 0x3b82f6,
        NotificationPriority::High => 0xf59e0b,
        NotificationPriority::Critical => 0xdc2626,
    }
}
