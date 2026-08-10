use crate::{
    config,
    domain::{HouseholdMode, NetworkOverview, PersonPresence, PersonPresenceState},
};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

pub(crate) fn evaluate_network_presence(
    household: &config::HouseholdConfig,
    network: &NetworkOverview,
    last_seen: &mut HashMap<String, DateTime<Utc>>,
    now: DateTime<Utc>,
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

pub(crate) fn household_presence_evidence(
    occupied_rooms: &[String],
    people_home: &[&str],
) -> String {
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

pub(crate) fn automatic_context_next_action(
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
