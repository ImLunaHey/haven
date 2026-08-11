mod model;
mod parser;

pub use model::{OnvifEvent, PullPointSubscription};

use super::ServiceClient;
use anyhow::Result;
use reqwest::Url;

const EVENT_NAMESPACE: &str = "http://www.onvif.org/ver10/events/wsdl";
const NOTIFICATION_NAMESPACE: &str = "http://docs.oasis-open.org/wsn/b-2";
const NOTIFICATION_ACTION_NAMESPACE: &str = "http://docs.oasis-open.org/wsn/bw-2";

pub async fn create_pull_point(
    client: &ServiceClient,
    event_service: &Url,
    lifetime_seconds: u64,
) -> Result<PullPointSubscription> {
    validate_lifetime(lifetime_seconds)?;
    let response = client
        .action(
            event_service,
            &format!("{EVENT_NAMESPACE}/EventPortType/CreatePullPointSubscriptionRequest"),
            &format!(
                "<tev:CreatePullPointSubscription xmlns:tev=\"{EVENT_NAMESPACE}\"><tev:InitialTerminationTime>PT{lifetime_seconds}S</tev:InitialTerminationTime></tev:CreatePullPointSubscription>"
            ),
        )
        .await?;
    parser::subscription(client, &response)
}

pub async fn pull_messages(
    client: &ServiceClient,
    subscription: &PullPointSubscription,
    timeout_seconds: u64,
    message_limit: u16,
) -> Result<Vec<OnvifEvent>> {
    anyhow::ensure!(
        (1..=60).contains(&timeout_seconds),
        "ONVIF PullMessages timeout must be between 1 and 60 seconds"
    );
    anyhow::ensure!(
        (1..=256).contains(&message_limit),
        "ONVIF PullMessages limit must be between 1 and 256"
    );
    let response = client
        .action(
            &subscription.endpoint,
            &format!("{EVENT_NAMESPACE}/PullPointSubscription/PullMessagesRequest"),
            &format!(
                "<tev:PullMessages xmlns:tev=\"{EVENT_NAMESPACE}\"><tev:Timeout>PT{timeout_seconds}S</tev:Timeout><tev:MessageLimit>{message_limit}</tev:MessageLimit></tev:PullMessages>"
            ),
        )
        .await?;
    parser::notifications(&response)
}

pub async fn renew_pull_point(
    client: &ServiceClient,
    subscription: &mut PullPointSubscription,
    lifetime_seconds: u64,
) -> Result<()> {
    validate_lifetime(lifetime_seconds)?;
    let response = client
        .action(
            &subscription.endpoint,
            &format!("{NOTIFICATION_ACTION_NAMESPACE}/SubscriptionManager/RenewRequest"),
            &format!(
                "<wsnt:Renew xmlns:wsnt=\"{NOTIFICATION_NAMESPACE}\"><wsnt:TerminationTime>PT{lifetime_seconds}S</wsnt:TerminationTime></wsnt:Renew>"
            ),
        )
        .await?;
    let values = super::xml::elements(&response, 2 * 1024 * 1024)?;
    subscription.termination_time = super::xml::first_text(&values, "TerminationTime")
        .map(chrono::DateTime::parse_from_rfc3339)
        .transpose()?
        .map(|value| value.with_timezone(&chrono::Utc));
    Ok(())
}

pub async fn unsubscribe_pull_point(
    client: &ServiceClient,
    subscription: &PullPointSubscription,
) -> Result<()> {
    client
        .action(
            &subscription.endpoint,
            &format!("{NOTIFICATION_ACTION_NAMESPACE}/SubscriptionManager/UnsubscribeRequest"),
            &format!("<wsnt:Unsubscribe xmlns:wsnt=\"{NOTIFICATION_NAMESPACE}\" />"),
        )
        .await?;
    Ok(())
}

fn validate_lifetime(seconds: u64) -> Result<()> {
    anyhow::ensure!(
        (30..=86_400).contains(&seconds),
        "ONVIF subscription lifetime must be between 30 seconds and one day"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subscription_lifetimes_are_bounded() {
        assert!(validate_lifetime(30).is_ok());
        assert!(validate_lifetime(86_400).is_ok());
        assert!(validate_lifetime(29).is_err());
        assert!(validate_lifetime(86_401).is_err());
    }
}
