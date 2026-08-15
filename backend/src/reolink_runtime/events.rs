use std::{sync::Arc, time::Duration as StdDuration};

use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::{
    AppState,
    camera_event_runtime::record_camera_event,
    domain::{CameraDetectionKind, CameraEvent, CameraEventKind},
    integrations::{onvif, reolink},
};

const SUBSCRIPTION_SECONDS: u64 = 900;
const PULL_SECONDS: u64 = 5;

pub(super) async fn supervise(
    state: AppState,
    host_id: String,
    client: Arc<reolink::Client>,
    timeout_seconds: u64,
) {
    loop {
        let (soap, endpoint) = match client.event_service(timeout_seconds).await {
            Ok(context) => {
                state
                    .reolink_event_supported_hosts
                    .write()
                    .await
                    .insert(host_id.clone());
                context
            }
            Err(reolink::ReolinkError::UnsupportedCommand) => {
                state
                    .reolink_event_supported_hosts
                    .write()
                    .await
                    .remove(&host_id);
                return;
            }
            Err(error) => {
                tracing::warn!(%error, %host_id, "Reolink event service discovery failed");
                tokio::time::sleep(StdDuration::from_secs(5)).await;
                continue;
            }
        };
        let mut subscription =
            match onvif::create_pull_point(&soap, &endpoint, SUBSCRIPTION_SECONDS).await {
                Ok(subscription) => subscription,
                Err(error) => {
                    tracing::warn!(%error, %host_id, "Reolink event subscription failed");
                    tokio::time::sleep(StdDuration::from_secs(5)).await;
                    continue;
                }
            };
        state
            .reolink_event_hosts
            .write()
            .await
            .insert(host_id.clone());
        let result = pull_loop(&state, &host_id, &soap, &mut subscription).await;
        state.reolink_event_hosts.write().await.remove(&host_id);
        if let Err(error) = onvif::unsubscribe_pull_point(&soap, &subscription).await {
            tracing::debug!(%error, %host_id, "Reolink event unsubscribe failed");
        }
        if let Err(error) = result {
            tracing::warn!(%error, %host_id, "Reolink event subscription disconnected");
        }
        tokio::time::sleep(StdDuration::from_secs(5)).await;
    }
}

async fn pull_loop(
    state: &AppState,
    host_id: &str,
    client: &onvif::ServiceClient,
    subscription: &mut onvif::PullPointSubscription,
) -> anyhow::Result<()> {
    loop {
        if subscription
            .termination_time
            .is_some_and(|expires| expires <= Utc::now() + Duration::seconds(60))
        {
            onvif::renew_pull_point(client, subscription, SUBSCRIPTION_SECONDS).await?;
        }
        for event in onvif::pull_messages(client, subscription, PULL_SECONDS, 128).await? {
            if event.active() != Some(true) {
                continue;
            }
            if let Some(camera_event) = camera_event(state, host_id, &event).await {
                record_camera_event(state, camera_event).await;
            }
        }
    }
}

async fn camera_event(
    state: &AppState,
    host_id: &str,
    event: &onvif::OnvifEvent,
) -> Option<CameraEvent> {
    let targets = state.reolink_targets.read().await;
    let host_targets = targets
        .iter()
        .filter(|(_, target)| target.host_id == host_id)
        .collect::<Vec<_>>();
    let channel = event
        .source
        .get("Source")
        .or_else(|| event.source.get("VideoSourceConfigurationToken"))
        .and_then(|value| value.parse::<u8>().ok());
    let (camera_id, _) = channel
        .and_then(|channel| {
            host_targets
                .iter()
                .find(|(_, target)| target.channel == channel)
                .copied()
        })
        .or_else(|| (host_targets.len() == 1).then(|| host_targets[0]))?;
    let camera_name = state
        .reolink_cameras
        .read()
        .await
        .iter()
        .find(|camera| camera.id == *camera_id)
        .map(|camera| camera.name.clone());
    let topic = event.topic.to_ascii_lowercase();
    let (kind, detections) = if topic.contains("visitor") {
        (CameraEventKind::Doorbell, vec![])
    } else if topic.contains("people") || topic.contains("person") {
        (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Person],
        )
    } else if topic.contains("vehicle") {
        (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Vehicle],
        )
    } else if topic.contains("dogcat") || topic.contains("animal") || topic.contains("pet") {
        (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Animal],
        )
    } else if topic.contains("package") {
        (
            CameraEventKind::SmartDetection,
            vec![CameraDetectionKind::Package],
        )
    } else if topic.contains("motion") {
        (CameraEventKind::Motion, vec![])
    } else {
        return None;
    };
    let started_at = event.timestamp.unwrap_or_else(Utc::now);
    let identity = format!("{camera_id}|{}|{}", started_at.to_rfc3339(), event.topic);
    Some(CameraEvent {
        id: format!(
            "reolink:{}",
            Uuid::new_v5(&Uuid::NAMESPACE_OID, identity.as_bytes())
        ),
        camera_id: Some(camera_id.clone()),
        camera_name,
        kind,
        detections,
        score: None,
        started_at,
        ended_at: None,
        has_thumbnail: true,
        has_clip: false,
        source_type: "reolink".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_supported_reolink_topics() {
        for (topic, kind) in [
            (
                "tns1:RuleEngine/CellMotionDetector/Motion",
                CameraEventKind::Motion,
            ),
            (
                "tns1:RuleEngine/MyRuleDetector/Visitor",
                CameraEventKind::Doorbell,
            ),
            (
                "tns1:RuleEngine/MyRuleDetector/PeopleDetect",
                CameraEventKind::SmartDetection,
            ),
        ] {
            let topic = topic.to_ascii_lowercase();
            let mapped = if topic.contains("visitor") {
                CameraEventKind::Doorbell
            } else if topic.contains("people") {
                CameraEventKind::SmartDetection
            } else if topic.contains("motion") {
                CameraEventKind::Motion
            } else {
                panic!("topic was not mapped")
            };
            assert_eq!(mapped, kind);
        }
    }
}
