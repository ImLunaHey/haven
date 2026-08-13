use anyhow::Result;
use reqwest::{Client, RequestBuilder};
use serde_json::json;

use crate::{config::NotificationProviderConfig, domain::DeliveryNotification};

use super::helpers::{decorated_title, path_url, plain_text, required, required_url};

pub(super) fn mailgun(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client
        .post(required_url(provider)?)
        .basic_auth("api", Some(required(&provider.token, "API key")?))
        .form(&[
            ("from", required(&provider.sender, "sender")?.to_owned()),
            ("to", required(&provider.recipient, "recipient")?.to_owned()),
            ("subject", decorated_title(notification)),
            ("text", notification.message.clone()),
        ]))
}

pub(super) fn sendgrid(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client
        .post("https://api.sendgrid.com/v3/mail/send")
        .bearer_auth(required(&provider.token, "API key")?)
        .json(&json!({
            "personalizations":[{"to":[{"email":required(&provider.recipient, "recipient")?}]}],
            "from":{"email":required(&provider.sender, "sender")?},
            "subject":decorated_title(notification),
            "content":[{"type":"text/plain","value":notification.message}]
        })))
}

pub(super) fn twilio(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    let url = path_url(
        "https://api.twilio.com/2010-04-01/Accounts",
        &[required(&provider.token, "account SID")?, "Messages.json"],
    )?;
    Ok(client
        .post(url)
        .basic_auth(
            &provider.token,
            Some(required(&provider.secret, "auth token")?),
        )
        .form(&[
            ("From", required(&provider.sender, "sender")?.to_owned()),
            ("To", required(&provider.recipient, "recipient")?.to_owned()),
            ("Body", plain_text(notification)),
        ]))
}

pub(super) fn clicksend(
    client: &Client,
    provider: &NotificationProviderConfig,
    notification: &DeliveryNotification,
) -> Result<RequestBuilder> {
    Ok(client
        .post("https://rest.clicksend.com/v3/sms/send")
        .basic_auth(
            required(&provider.sender, "username")?,
            Some(required(&provider.token, "API key")?),
        )
        .json(&json!({"messages":[{
            "source":"haven",
            "body":plain_text(notification),
            "to":required(&provider.recipient, "recipient")?
        }]})))
}
