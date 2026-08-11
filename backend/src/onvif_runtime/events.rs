use super::camera;
use crate::{
    AppState,
    camera_event_runtime::record_camera_event,
    config::OnvifConfig,
    domain::{CameraEvent, CameraEventKind},
    integrations::onvif,
    onvif_state::OnvifRuntimeCamera,
};
use chrono::{Duration, Utc};
use uuid::Uuid;

pub(super) async fn supervise(state: AppState, config: OnvifConfig, id: String) {
    loop {
        let Some(camera) = state.onvif.camera(&id).await else {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            continue;
        };
        let Some(endpoint) = camera.endpoints.events.as_ref() else {
            return;
        };
        let mut subscription =
            match onvif::create_pull_point(&camera.client, endpoint, config.subscription_seconds)
                .await
            {
                Ok(subscription) => subscription,
                Err(error) => {
                    tracing::warn!(camera = %id, %error, "ONVIF event subscription failed");
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                    continue;
                }
            };
        state.onvif.set_event_connected(&id, true).await;
        let result = pull_loop(&state, &config, &camera, &mut subscription).await;
        state.onvif.set_event_connected(&id, false).await;
        if let Err(error) = onvif::unsubscribe_pull_point(&camera.client, &subscription).await {
            tracing::debug!(camera = %id, %error, "ONVIF event unsubscribe failed");
        }
        if let Err(error) = result {
            tracing::warn!(camera = %id, %error, "ONVIF event stream disconnected");
        }
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    }
}

async fn pull_loop(
    state: &AppState,
    config: &OnvifConfig,
    camera: &OnvifRuntimeCamera,
    subscription: &mut onvif::PullPointSubscription,
) -> anyhow::Result<()> {
    loop {
        if subscription
            .termination_time
            .is_some_and(|expires| expires <= Utc::now() + Duration::seconds(60))
        {
            onvif::renew_pull_point(&camera.client, subscription, config.subscription_seconds)
                .await?;
        }
        let events =
            onvif::pull_messages(&camera.client, subscription, config.event_pull_seconds, 128)
                .await?;
        for event in events {
            camera::ingest_event_state(state, camera, &event).await;
            if let Some(event) = camera_event(camera, &event) {
                record_camera_event(state, event).await;
            }
        }
    }
}

fn camera_event(camera: &OnvifRuntimeCamera, event: &onvif::OnvifEvent) -> Option<CameraEvent> {
    let active = event.active()?;
    if !active {
        return None;
    }
    let topic = event.topic.to_ascii_lowercase();
    let kind = if topic.contains("motion") {
        CameraEventKind::Motion
    } else if topic.contains("digitalinput") || topic.contains("input") {
        CameraEventKind::CameraUpdate
    } else {
        return None;
    };
    let started_at = event.timestamp.unwrap_or_else(Utc::now);
    let identity = format!(
        "{}|{}|{}|{}|{}",
        camera.id,
        started_at.to_rfc3339(),
        event.topic,
        canonical_items(&event.source),
        canonical_items(&event.data)
    );
    Some(CameraEvent {
        id: format!(
            "onvif:{}",
            Uuid::new_v5(&Uuid::NAMESPACE_OID, identity.as_bytes())
        ),
        camera_id: Some(camera.id.clone()),
        camera_name: Some(camera.config.name.clone()),
        kind,
        detections: vec![],
        score: None,
        started_at,
        ended_at: None,
        // ONVIF snapshots are live images, not retained event-time thumbnails.
        has_thumbnail: false,
        has_clip: false,
        source_type: "onvif".into(),
    })
}

fn canonical_items(items: &std::collections::HashMap<String, String>) -> String {
    let mut items = items.iter().collect::<Vec<_>>();
    items.sort_by(|left, right| left.0.cmp(right.0).then_with(|| left.1.cmp(right.1)));
    items
        .into_iter()
        .map(|(name, value)| format!("{}:{}:{}:{}", name.len(), name, value.len(), value))
        .collect::<Vec<_>>()
        .join("|")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::{CameraChannel, CameraRecordingMode},
        integrations::onvif::{MediaProfile, ServiceClient, ServiceEndpoints},
        onvif_state::OnvifRuntimeCamera,
    };
    use reqwest::Url;
    use std::collections::HashMap;

    fn runtime() -> OnvifRuntimeCamera {
        let endpoint = Url::parse("http://10.0.0.20/onvif/device_service").expect("URL");
        OnvifRuntimeCamera {
            id: "onvif:front".into(),
            address: "onvif:front".into(),
            config: crate::config::OnvifCameraConfig {
                id: "front".into(),
                name: "Front Door".into(),
                ..Default::default()
            },
            client: ServiceClient::new(&endpoint, None, true, 2).expect("client"),
            information: crate::integrations::onvif::DeviceInformation::default(),
            endpoints: ServiceEndpoints::default(),
            media_version: crate::integrations::onvif::MediaVersion::One,
            profile: MediaProfile::default(),
            profiles: vec![],
            presets: vec![],
            imaging: None,
            auxiliary_commands: vec![],
            wiper_active: None,
            recording_inventory: onvif::RecordingInventory::default(),
            snapshot_uri: Some(endpoint),
            stream_uri: None,
            device: crate::domain::CameraDevice {
                id: "onvif:front".into(),
                name: "Front Door".into(),
                model: "Camera".into(),
                integration: "onvif".into(),
                live_stream_url: None,
                online: true,
                recording: false,
                recording_mode: CameraRecordingMode::Never,
                motion_detection: true,
                firmware: None,
                ip_address: None,
                network_client_id: None,
                connected_to: None,
                connected_to_id: None,
                poe_power_w: None,
                has_smart_detect: false,
                has_package_camera: false,
                has_speaker: false,
                microphone_enabled: false,
                last_seen: None,
                channels: vec![CameraChannel {
                    id: 0,
                    name: "Main".into(),
                    width: 1280,
                    height: 720,
                    fps: 15,
                }],
            },
        }
    }

    #[test]
    fn creates_stable_events_only_for_active_camera_topics() {
        let event = onvif::OnvifEvent {
            topic: "tns1:RuleEngine/Motion".into(),
            timestamp: Some(Utc::now()),
            data: HashMap::from([("IsMotion".into(), "true".into())]),
            ..Default::default()
        };
        let first = camera_event(&runtime(), &event).expect("event");
        let second = camera_event(&runtime(), &event).expect("event");
        assert_eq!(first.id, second.id);
        assert_eq!(first.kind, CameraEventKind::Motion);
        let inactive = onvif::OnvifEvent {
            data: HashMap::from([("IsMotion".into(), "false".into())]),
            ..event
        };
        assert!(camera_event(&runtime(), &inactive).is_none());
    }

    #[test]
    fn event_identity_is_independent_of_map_insertion_order() {
        let left = HashMap::from([("b".into(), "2".into()), ("a".into(), "1".into())]);
        let right = HashMap::from([("a".into(), "1".into()), ("b".into(), "2".into())]);
        assert_eq!(canonical_items(&left), canonical_items(&right));
    }
}
