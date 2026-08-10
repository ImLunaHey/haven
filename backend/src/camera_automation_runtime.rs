use crate::{
    AppState,
    automation_conditions::conditions_match,
    automation_runtime::dispatch_automation,
    automation_transition_runtime::automation_in_cooldown,
    domain::{AutomationTrigger, CameraEvent},
};
use chrono::Utc;

pub(crate) async fn evaluate_camera_event(state: &AppState, event: &CameraEvent) {
    let automations = state.automations.read().await.clone();
    for automation in automations
        .into_iter()
        .filter(|automation| trigger_matches(&automation.trigger, automation.enabled, event))
    {
        if automation_in_cooldown(&automation, Utc::now())
            || !conditions_match(state, &automation.conditions).await
        {
            continue;
        }
        if let Some(stored) = state
            .automations
            .write()
            .await
            .iter_mut()
            .find(|stored| stored.id == automation.id)
        {
            stored.last_run = Some(Utc::now());
        }
        let state = state.clone();
        let reason = event_reason(event);
        tokio::spawn(async move {
            dispatch_automation(&state, &automation, "camera_event", &reason).await;
        });
    }
}

fn event_reason(event: &CameraEvent) -> String {
    let camera = event.camera_name.as_deref().unwrap_or("A camera");
    if event.detections.is_empty() {
        format!("{camera} reported a {:?} event.", event.kind)
    } else {
        let detections = event
            .detections
            .iter()
            .map(|detection| format!("{detection:?}").to_lowercase())
            .collect::<Vec<_>>()
            .join(" and ");
        format!("{camera} detected {detections}.")
    }
}

fn trigger_matches(trigger: &AutomationTrigger, enabled: bool, event: &CameraEvent) -> bool {
    enabled
        && matches!(
            trigger,
            AutomationTrigger::CameraEvent {
                camera_id,
                kind,
                detection,
            } if camera_id
                .as_deref()
                .is_none_or(|camera_id| event.camera_id.as_deref() == Some(camera_id))
                && kind.as_ref().is_none_or(|kind| kind == &event.kind)
                && detection
                    .as_ref()
                    .is_none_or(|detection| event.detections.contains(detection))
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CameraDetectionKind, CameraEventKind};

    #[test]
    fn detection_matches_camera_kind_and_detection() {
        let event = CameraEvent {
            id: "event".into(),
            camera_id: Some("balcony".into()),
            camera_name: Some("Balcony camera".into()),
            kind: CameraEventKind::SmartDetection,
            detections: vec![CameraDetectionKind::Person],
            score: Some(92.0),
            started_at: Utc::now(),
            ended_at: None,
            has_thumbnail: true,
            has_clip: false,
            source_type: "smartDetectZone".into(),
        };
        let trigger = AutomationTrigger::CameraEvent {
            camera_id: Some("balcony".into()),
            kind: Some(CameraEventKind::SmartDetection),
            detection: Some(CameraDetectionKind::Person),
        };

        assert!(trigger_matches(&trigger, true, &event));
        assert!(!trigger_matches(&trigger, false, &event));
        assert!(!trigger_matches(
            &AutomationTrigger::CameraEvent {
                camera_id: Some("front-door".into()),
                kind: None,
                detection: Some(CameraDetectionKind::Person),
            },
            true,
            &event,
        ));
        assert!(!trigger_matches(
            &AutomationTrigger::CameraEvent {
                camera_id: None,
                kind: None,
                detection: Some(CameraDetectionKind::Vehicle),
            },
            true,
            &event,
        ));
    }
}
