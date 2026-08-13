use anyhow::Result;
use reqwest::{Client, RequestBuilder, Url};
use serde_json::json;

use crate::{
    config::NotificationProviderConfig,
    domain::{DeliveryNotification, NotificationPriority},
};

use super::helpers::{
    decorated_title, default_base, integer_priority, lifetime_minutes, lifetime_seconds, path_url,
    required, required_url,
};

pub(super) fn pushover(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    let mut form = vec![
        (
            "token",
            required(&provider.token, "application token")?.to_owned(),
        ),
        ("user", required(&provider.secret, "user key")?.to_owned()),
        ("title", notification.title.clone()),
        ("message", notification.message.clone()),
        (
            "priority",
            integer_priority(notification.priority).to_owned(),
        ),
        ("sound", notification.sound.clone()),
    ];
    let lifetime = lifetime_seconds(notification);
    if notification.priority == NotificationPriority::Critical {
        form.push(("retry", notification.retry_seconds.max(30).to_string()));
        form.push(("expire", lifetime.min(10_800).to_string()));
    } else {
        form.push(("ttl", lifetime.to_string()));
    }
    Ok(client
        .post("https://api.pushover.net/1/messages.json")
        .form(&form))
}

pub(super) fn pushbullet(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client
        .post("https://api.pushbullet.com/v2/pushes")
        .bearer_auth(required(&provider.token, "access token")?)
        .json(&json!({
            "type":"note",
            "title":decorated_title(notification),
            "body":notification.message
        })))
}

pub(super) fn ntfy(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    let request = client
        .post(path_url(
            default_base(provider, "https://ntfy.sh"),
            &[required(&provider.topic, "topic")?],
        )?)
        .header("Title", &notification.title)
        .header("Priority", ntfy_priority(notification.priority))
        .header("Tags", priority_tag(notification.priority));
    let request = if provider.token.trim().is_empty() {
        request
    } else {
        request.bearer_auth(provider.token.trim())
    };
    Ok(request.body(notification.message.clone()))
}

pub(super) fn apprise(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client
        .post(path_url(
            required_url(provider)?,
            &["notify", required(&provider.token, "configuration key")?],
        )?)
        .json(&json!({
            "title":notification.title,
            "body":notification.message,
            "type":apprise_type(notification.priority)
        })))
}

pub(super) fn simplepush(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client.post("https://api.simplepush.io/send").json(&json!({
        "key":required(&provider.token, "key")?,
        "title":decorated_title(notification),
        "msg":notification.message
    })))
}

pub(super) fn pushsafer(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    let mut form = vec![
        ("k", required(&provider.token, "private key")?.to_owned()),
        ("t", notification.title.clone()),
        ("m", notification.message.clone()),
        ("pr", integer_priority(notification.priority).to_owned()),
        ("l", lifetime_minutes(notification).to_string()),
    ];
    if notification.sound != "default" {
        form.push(("s", notification.sound.clone()));
    }
    if notification.priority == NotificationPriority::Critical {
        form.push(("re", notification.retry_seconds.max(60).to_string()));
        form.push(("ex", lifetime_seconds(notification).min(10_800).to_string()));
    }
    Ok(client.post("https://www.pushsafer.com/api").form(&form))
}

pub(super) fn prowl(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client
        .post("https://api.prowlapp.com/publicapi/add")
        .form(&[
            ("apikey", required(&provider.token, "API key")?),
            ("application", notification.title.as_str()),
            ("event", notification.title.as_str()),
            ("description", notification.message.as_str()),
            ("priority", integer_priority(notification.priority)),
        ]))
}

pub(super) fn join(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    let mut url = Url::parse("https://joinjoaomgcd.appspot.com/_ah/api/messaging/v1/sendPush")?;
    url.query_pairs_mut()
        .append_pair("apikey", required(&provider.token, "API key")?)
        .append_pair("deviceIds", required(&provider.recipient, "device IDs")?)
        .append_pair("title", &decorated_title(notification))
        .append_pair("text", &notification.message);
    Ok(client.get(url))
}

fn ntfy_priority(priority: NotificationPriority) -> &'static str {
    match priority {
        NotificationPriority::Low => "low",
        NotificationPriority::Normal => "default",
        NotificationPriority::High => "high",
        NotificationPriority::Critical => "max",
    }
}

fn priority_tag(priority: NotificationPriority) -> &'static str {
    match priority {
        NotificationPriority::Low => "information_source",
        NotificationPriority::Normal => "house",
        NotificationPriority::High => "warning",
        NotificationPriority::Critical => "rotating_light",
    }
}

fn apprise_type(priority: NotificationPriority) -> &'static str {
    match priority {
        NotificationPriority::Critical => "failure",
        NotificationPriority::High => "warning",
        NotificationPriority::Low | NotificationPriority::Normal => "info",
    }
}
