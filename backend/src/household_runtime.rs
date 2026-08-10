use crate::{
    AppState, config,
    domain::{
        CapabilityKind, CapabilityValue, HouseholdContext, HouseholdMode, NetworkOverview,
        PersonPresence, PersonPresenceState, RealtimeEvent,
    },
    evaluate_household_mode_transition, record_activity,
};
use chrono::{Timelike, Utc};
use std::collections::HashMap;

pub(crate) async fn context_engine(state: AppState) {
    let mut empty_since = None;
    let mut person_last_seen = HashMap::new();
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(5));
    loop {
        tick.tick().await;
        let household = state.config.load().household.clone();
        let grace_seconds = household.away_grace_seconds;
        let occupied_rooms = {
            let home = state.home.read().await;
            home.rooms
                .iter()
                .filter(|room| {
                    room.devices
                        .iter()
                        .flat_map(|device| &device.capabilities)
                        .any(|capability| {
                            matches!(capability.kind, CapabilityKind::Occupancy)
                                && capability.value == CapabilityValue::Boolean(true)
                        })
                })
                .map(|room| room.name.clone())
                .collect::<Vec<_>>()
        };
        let now = Utc::now();
        let network = state.network.read().await.clone();
        let people = evaluate_network_presence(&household, &network, &mut person_last_seen, now);
        let people_home = people
            .iter()
            .filter(|person| person.state == PersonPresenceState::Home)
            .map(|person| person.name.as_str())
            .collect::<Vec<_>>();
        let network_unknown = people
            .iter()
            .any(|person| person.state == PersonPresenceState::Unknown);
        let presence_active = !occupied_rooms.is_empty() || !people_home.is_empty();
        let current = state.context.read().await.clone();
        if current.manual_until.is_some_and(|until| until > now) {
            empty_since = None;
            update_context_observation(
                &state,
                occupied_rooms,
                people,
                current.evidence,
                format!(
                    "Automatic mode selection resumes at {}.",
                    current
                        .manual_until
                        .map(|until| until.format("%H:%M UTC").to_string())
                        .unwrap_or_default()
                ),
            )
            .await;
            continue;
        }
        if network_unknown && !presence_active {
            empty_since = None;
            update_context_observation(
                &state,
                occupied_rooms,
                people,
                "Room sensors are quiet while trusted network presence reconnects.".into(),
                "Away mode is paused until presence confidence returns.".into(),
            )
            .await;
        } else if !presence_active {
            let since = *empty_since.get_or_insert(now);
            let elapsed = (now - since).num_seconds();
            if elapsed >= grace_seconds {
                let quiet_period = quiet_period_label(grace_seconds);
                transition_mode(
                    &state,
                    HouseholdMode::Away,
                    format!("No room or trusted person has reported presence for {quiet_period}."),
                    None,
                    occupied_rooms,
                    people,
                )
                .await;
            } else {
                update_context_observation(
                    &state,
                    occupied_rooms,
                    people,
                    "No trusted presence is currently detected.".into(),
                    format!(
                        "Away mode in {} minutes if the home stays quiet.",
                        ((grace_seconds - elapsed + 59) / 60).max(1)
                    ),
                )
                .await;
            }
        } else {
            empty_since = None;
            let night =
                now.hour() >= household.quiet_hours_start || now.hour() < household.quiet_hours_end;
            let evidence = household_presence_evidence(&occupied_rooms, &people_home);
            transition_mode(
                &state,
                if night {
                    HouseholdMode::Night
                } else {
                    HouseholdMode::Home
                },
                evidence,
                None,
                occupied_rooms,
                people,
            )
            .await;
        }
    }
}

fn evaluate_network_presence(
    household: &config::HouseholdConfig,
    network: &NetworkOverview,
    last_seen: &mut HashMap<String, chrono::DateTime<Utc>>,
    now: chrono::DateTime<Utc>,
) -> Vec<PersonPresence> {
    let network_connected = network.status == "connected";
    household
        .members
        .iter()
        .map(|member| {
            let client = network.clients.iter().find(|client| {
                member
                    .network_client_ids
                    .iter()
                    .any(|id| id.eq_ignore_ascii_case(&client.id))
            });
            if network_connected && let Some(client) = client {
                last_seen.insert(member.id.clone(), now);
                return PersonPresence {
                    id: member.id.clone(),
                    name: member.name.clone(),
                    state: PersonPresenceState::Home,
                    source: Some(match &client.connected_to {
                        Some(access_point) => format!("{} · {access_point}", client.name),
                        None => client.name.clone(),
                    }),
                };
            }
            if last_seen.get(&member.id).is_some_and(|seen| {
                (now - *seen).num_seconds() <= household.network_presence_grace_seconds
            }) {
                return PersonPresence {
                    id: member.id.clone(),
                    name: member.name.clone(),
                    state: PersonPresenceState::Home,
                    source: Some("Recently seen on the home network".into()),
                };
            }
            PersonPresence {
                id: member.id.clone(),
                name: member.name.clone(),
                state: if network_connected {
                    PersonPresenceState::Away
                } else {
                    PersonPresenceState::Unknown
                },
                source: (!network_connected).then(|| "UniFi presence is reconnecting".into()),
            }
        })
        .collect()
}

fn household_presence_evidence(occupied_rooms: &[String], people_home: &[&str]) -> String {
    match (people_home.is_empty(), occupied_rooms.is_empty()) {
        (false, false) => format!(
            "{} at home, with presence active in {}.",
            people_home.join(" and "),
            occupied_rooms.join(", ")
        ),
        (false, true) => format!(
            "{} at home through a trusted network device.",
            people_home.join(" and ")
        ),
        (true, false) => format!("Presence is active in {}.", occupied_rooms.join(", ")),
        (true, true) => "No trusted presence is currently detected.".into(),
    }
}

pub(crate) fn quiet_period_label(seconds: i64) -> String {
    if seconds < 60 {
        format!("{seconds} seconds")
    } else {
        let minutes = seconds / 60;
        format!(
            "{minutes} {}",
            if minutes == 1 { "minute" } else { "minutes" }
        )
    }
}

pub(crate) async fn transition_mode(
    state: &AppState,
    mode: HouseholdMode,
    evidence: String,
    manual_until: Option<chrono::DateTime<Utc>>,
    occupied_rooms: Vec<String>,
    people: Vec<PersonPresence>,
) {
    let previous = state.context.read().await.mode.clone();
    if previous == mode && manual_until.is_none() {
        let next_action = automatic_context_next_action(&mode, &state.config.load().household);
        update_context_observation(state, occupied_rooms, people, evidence, next_action).await;
        return;
    }
    let next_action = automatic_context_next_action(&mode, &state.config.load().household);
    let context = HouseholdContext {
        mode: mode.clone(),
        occupied_rooms,
        people,
        evidence: evidence.clone(),
        next_action,
        since: Utc::now(),
        manual_until,
    };
    *state.context.write().await = context.clone();
    let label = format!("{mode:?}");
    record_activity(
        state,
        "context",
        format!("{label} mode activated"),
        evidence,
        "Household automations are evaluating the new mode.".into(),
    )
    .await;
    let _ = state.tx.send(RealtimeEvent::ContextChanged { context });
    evaluate_household_mode_transition(state, &previous, &mode).await;
}

fn automatic_context_next_action(
    mode: &HouseholdMode,
    household: &config::HouseholdConfig,
) -> String {
    match mode {
        HouseholdMode::Home => "Haven will adapt as presence moves between rooms.".into(),
        HouseholdMode::Away => "Haven is watching for unexpected activity and your return.".into(),
        HouseholdMode::Night => format!(
            "Quiet-hour routines remain active until {:02}:00 UTC.",
            household.quiet_hours_end
        ),
        HouseholdMode::Holiday => "Holiday mode remains active until its override expires.".into(),
    }
}

async fn update_context_observation(
    state: &AppState,
    occupied_rooms: Vec<String>,
    people: Vec<PersonPresence>,
    evidence: String,
    next_action: String,
) {
    let changed = {
        let mut context = state.context.write().await;
        let changed = context.occupied_rooms != occupied_rooms
            || context.people != people
            || context.evidence != evidence
            || context.next_action != next_action;
        context.occupied_rooms = occupied_rooms;
        context.people = people;
        context.evidence = evidence;
        context.next_action = next_action;
        changed.then(|| context.clone())
    };
    if let Some(context) = changed {
        let _ = state.tx.send(RealtimeEvent::ContextChanged { context });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::NetworkClient;
    use chrono::{Duration, TimeZone};

    fn household_with_tracked_member() -> config::HouseholdConfig {
        config::HouseholdConfig {
            network_presence_grace_seconds: 300,
            members: vec![config::HouseholdMemberConfig {
                id: "luna".into(),
                name: "Luna".into(),
                network_client_ids: vec!["client:phone".into()],
            }],
            ..config::HouseholdConfig::default()
        }
    }

    fn presence_network(status: &str, clients: Vec<NetworkClient>) -> NetworkOverview {
        NetworkOverview {
            generated_at: Utc::now(),
            status: status.into(),
            devices: vec![],
            clients,
            total_poe_power_w: 0.0,
            download_bps: 0.0,
            upload_bps: 0.0,
        }
    }

    #[test]
    fn active_trusted_network_client_marks_person_home() {
        let now = Utc
            .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
            .single()
            .expect("valid observation time");
        let network = presence_network(
            "connected",
            vec![NetworkClient {
                id: "CLIENT:PHONE".into(),
                name: "Luna's phone".into(),
                vendor: Some("Apple".into()),
                ip_address: Some("10.0.0.60".into()),
                connection: "wireless".into(),
                network: Some("Default".into()),
                connected_to: Some("Lounge AP".into()),
                connected_to_id: None,
                signal_dbm: Some(-52),
                uptime_seconds: Some(600),
                download_bps: 0.0,
                upload_bps: 0.0,
            }],
        );
        let people = evaluate_network_presence(
            &household_with_tracked_member(),
            &network,
            &mut HashMap::new(),
            now,
        );

        assert_eq!(people[0].state, PersonPresenceState::Home);
        assert_eq!(
            people[0].source.as_deref(),
            Some("Luna's phone · Lounge AP")
        );
    }

    #[test]
    fn presence_grace_absorbs_sleeping_wifi_clients_before_marking_away() {
        let now = Utc
            .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
            .single()
            .expect("valid observation time");
        let household = household_with_tracked_member();
        let network = presence_network("connected", vec![]);
        let mut last_seen = HashMap::from([("luna".into(), now)]);

        let sleeping = evaluate_network_presence(
            &household,
            &network,
            &mut last_seen,
            now + Duration::seconds(299),
        );
        let away = evaluate_network_presence(
            &household,
            &network,
            &mut last_seen,
            now + Duration::seconds(301),
        );

        assert_eq!(sleeping[0].state, PersonPresenceState::Home);
        assert_eq!(away[0].state, PersonPresenceState::Away);
    }

    #[test]
    fn controller_outage_never_infers_that_a_person_left() {
        let now = Utc
            .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
            .single()
            .expect("valid observation time");
        let people = evaluate_network_presence(
            &household_with_tracked_member(),
            &presence_network("error", vec![]),
            &mut HashMap::new(),
            now,
        );

        assert_eq!(people[0].state, PersonPresenceState::Unknown);
        assert_eq!(
            household_presence_evidence(&["Lounge".into()], &[]),
            "Presence is active in Lounge."
        );
    }

    #[test]
    fn timing_copy_comes_from_household_config() {
        let household = config::HouseholdConfig {
            away_grace_seconds: 1_200,
            quiet_hours_end: 7,
            ..config::HouseholdConfig::default()
        };

        assert_eq!(
            quiet_period_label(household.away_grace_seconds),
            "20 minutes"
        );
        assert_eq!(
            automatic_context_next_action(&HouseholdMode::Night, &household),
            "Quiet-hour routines remain active until 07:00 UTC."
        );
    }

    #[test]
    fn grace_period_is_human_readable() {
        assert_eq!(quiet_period_label(10), "10 seconds");
        assert_eq!(quiet_period_label(60), "1 minute");
        assert_eq!(quiet_period_label(900), "15 minutes");
    }
}
