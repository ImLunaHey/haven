use super::ApiError;
use crate::{
    AppState, SonosAlarmSummary, SonosFavoriteSummary, SonosGroupSummary, SonosOverview,
    SonosPlayerSummary, integrations::sonos,
};
use axum::{Json, extract::State};

pub(crate) async fn overview(
    State(state): State<AppState>,
) -> Result<Json<SonosOverview>, ApiError> {
    let status = state.sonos.status().await;
    let topology = state.sonos.topology().await;
    let favorites = state.sonos.favorites().await;
    let alarms = state.sonos.alarms().await;
    let mut players = Vec::new();
    let mut groups = Vec::new();
    if let Some(topology) = topology {
        for group in topology.groups {
            let visible = group
                .members
                .iter()
                .filter(|member| !member.invisible)
                .collect::<Vec<_>>();
            let member_ids = visible
                .iter()
                .filter_map(|member| sonos::address(&member.uid))
                .collect::<Vec<_>>();
            let name = visible
                .iter()
                .map(|member| member.name.as_str())
                .collect::<Vec<_>>()
                .join(" + ");
            for member in visible {
                if let Some(id) = sonos::address(&member.uid) {
                    players.push(SonosPlayerSummary {
                        id,
                        name: member.name.clone(),
                        model: member.model_name.clone(),
                        software_version: member.software_version.clone(),
                        group_id: group.id.clone(),
                        coordinator: member.uid == group.coordinator,
                        satellites: member
                            .satellites
                            .iter()
                            .filter_map(|uid| sonos::address(uid))
                            .collect(),
                    });
                }
            }
            groups.push(SonosGroupSummary {
                id: group.id,
                name: if name.is_empty() {
                    "Sonos group".into()
                } else {
                    name
                },
                coordinator_id: format!("sonos:{}", group.coordinator),
                member_ids,
            });
        }
    }
    players.sort_by(|left, right| left.name.cmp(&right.name));
    groups.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(Json(SonosOverview {
        status,
        event_subscriptions: state.sonos.subscription_count(),
        groups,
        players,
        alarms: alarms
            .iter()
            .map(|alarm| alarm_summary(alarm, &favorites))
            .collect(),
    }))
}

pub(crate) async fn favorites(State(state): State<AppState>) -> Json<Vec<SonosFavoriteSummary>> {
    Json(
        state
            .sonos
            .favorites()
            .await
            .into_iter()
            .map(|favorite| SonosFavoriteSummary {
                id: favorite.id,
                title: favorite.title,
                subtitle: favorite.subtitle,
                has_artwork: favorite.artwork_url.is_some(),
            })
            .collect(),
    )
}

pub(super) fn alarm_summary(
    alarm: &sonos::SonosAlarm,
    favorites: &[sonos::SonosFavorite],
) -> SonosAlarmSummary {
    let favorite = favorites
        .iter()
        .find(|favorite| favorite.uri == alarm.program_uri);
    let source_title = if alarm.program_uri == "x-rincon-buzzer:0" {
        "Sonos chime".into()
    } else {
        favorite
            .map(|favorite| favorite.title.clone())
            .unwrap_or_else(|| "Custom source".into())
    };
    SonosAlarmSummary {
        id: alarm.id,
        start_time: alarm.start_time.clone(),
        duration: (!alarm.duration.is_empty()).then(|| alarm.duration.clone()),
        recurrence: alarm.recurrence.clone(),
        enabled: alarm.enabled,
        player_id: format!("sonos:{}", alarm.room_uid),
        source_title,
        favorite_id: favorite.map(|favorite| favorite.id.clone()),
        play_mode: alarm.play_mode.to_ascii_lowercase(),
        volume: alarm.volume,
        include_linked_zones: alarm.include_linked_zones,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presents_chime_alarms_without_exposing_protocol_metadata() {
        let alarm = sonos::SonosAlarm {
            id: 3,
            start_time: "07:00:00".into(),
            duration: String::new(),
            recurrence: "WEEKDAYS".into(),
            enabled: true,
            room_uid: "RINCON_A".into(),
            program_uri: "x-rincon-buzzer:0".into(),
            program_metadata: String::new(),
            play_mode: "NORMAL".into(),
            volume: 20,
            include_linked_zones: false,
        };
        let summary = alarm_summary(&alarm, &[]);
        assert_eq!(summary.source_title, "Sonos chime");
        assert_eq!(summary.player_id, "sonos:RINCON_A");
        assert!(summary.favorite_id.is_none());
        assert!(summary.duration.is_none());
    }

    #[test]
    fn presents_a_favourite_identity_without_protocol_metadata() {
        let alarm = sonos::SonosAlarm {
            id: 4,
            start_time: "08:00:00".into(),
            duration: String::new(),
            recurrence: "ONCE".into(),
            enabled: true,
            room_uid: "RINCON_A".into(),
            program_uri: "x-sonosapi-stream:station".into(),
            program_metadata: "private protocol metadata".into(),
            play_mode: "NORMAL".into(),
            volume: 18,
            include_linked_zones: false,
        };
        let favorites = vec![sonos::SonosFavorite {
            id: "FV:2/1".into(),
            title: "Morning radio".into(),
            subtitle: None,
            uri: alarm.program_uri.clone(),
            metadata: alarm.program_metadata.clone(),
            artwork_url: None,
        }];

        let summary = alarm_summary(&alarm, &favorites);

        assert_eq!(summary.source_title, "Morning radio");
        assert_eq!(summary.favorite_id.as_deref(), Some("FV:2/1"));
    }
}
