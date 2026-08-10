use crate::household_presence::{
    automatic_context_next_action, evaluate_network_presence, household_presence_evidence,
    quiet_period_label,
};
use crate::{
    AppState,
    activity_runtime::record_activity,
    config,
    domain::{
        CapabilityKind, CapabilityValue, HouseholdContext, HouseholdMode, PersonPresence,
        PersonPresenceState, RealtimeEvent,
    },
    household_automation_runtime::evaluate_household_mode_transition,
};
use chrono::{DateTime, Timelike, Utc};
use std::collections::HashMap;

pub(crate) async fn context_engine(state: AppState) {
    let mut empty_since = None;
    let mut person_last_seen = HashMap::new();
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(5));
    loop {
        tick.tick().await;
        let now = Utc::now();
        let observation = observe_household(&state, &mut person_last_seen, now).await;
        apply_automatic_context(&state, observation, now, &mut empty_since).await;
    }
}

struct PresenceObservation {
    household: config::HouseholdConfig,
    occupied_rooms: Vec<String>,
    people: Vec<PersonPresence>,
    people_home: Vec<String>,
    network_unknown: bool,
}

async fn observe_household(
    state: &AppState,
    person_last_seen: &mut HashMap<String, DateTime<Utc>>,
    now: DateTime<Utc>,
) -> PresenceObservation {
    let household = state.config.load().household.clone();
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
    let network = state.network.read().await.clone();
    let people = evaluate_network_presence(&household, &network, person_last_seen, now);
    let people_home = people
        .iter()
        .filter(|person| person.state == PersonPresenceState::Home)
        .map(|person| person.name.clone())
        .collect();
    let network_unknown = people
        .iter()
        .any(|person| person.state == PersonPresenceState::Unknown);
    PresenceObservation {
        household,
        occupied_rooms,
        people,
        people_home,
        network_unknown,
    }
}

async fn apply_automatic_context(
    state: &AppState,
    observation: PresenceObservation,
    now: DateTime<Utc>,
    empty_since: &mut Option<DateTime<Utc>>,
) {
    let PresenceObservation {
        household,
        occupied_rooms,
        people,
        people_home,
        network_unknown,
    } = observation;
    let presence_active = !occupied_rooms.is_empty() || !people_home.is_empty();
    let current = state.context.read().await.clone();
    if current.manual_until.is_some_and(|until| until > now) {
        *empty_since = None;
        let resumes_at = current
            .manual_until
            .map(|until| until.format("%H:%M UTC").to_string())
            .unwrap_or_default();
        update_context_observation(
            state,
            occupied_rooms,
            people,
            current.evidence,
            format!("Automatic mode selection resumes at {resumes_at}."),
        )
        .await;
    } else if network_unknown && !presence_active {
        *empty_since = None;
        update_context_observation(
            state,
            occupied_rooms,
            people,
            "Room sensors are quiet while trusted network presence reconnects.".into(),
            "Away mode is paused until presence confidence returns.".into(),
        )
        .await;
    } else if !presence_active {
        apply_empty_home_observation(state, occupied_rooms, people, now, empty_since).await;
    } else {
        *empty_since = None;
        let night =
            now.hour() >= household.quiet_hours_start || now.hour() < household.quiet_hours_end;
        let people_home = people_home.iter().map(String::as_str).collect::<Vec<_>>();
        transition_mode(
            state,
            if night {
                HouseholdMode::Night
            } else {
                HouseholdMode::Home
            },
            household_presence_evidence(&occupied_rooms, &people_home),
            None,
            occupied_rooms,
            people,
        )
        .await;
    }
}

async fn apply_empty_home_observation(
    state: &AppState,
    occupied_rooms: Vec<String>,
    people: Vec<PersonPresence>,
    now: DateTime<Utc>,
    empty_since: &mut Option<DateTime<Utc>>,
) {
    let grace_seconds = state.config.load().household.away_grace_seconds;
    let since = *empty_since.get_or_insert(now);
    let elapsed = (now - since).num_seconds();
    if elapsed >= grace_seconds {
        let quiet_period = quiet_period_label(grace_seconds);
        transition_mode(
            state,
            HouseholdMode::Away,
            format!("No room or trusted person has reported presence for {quiet_period}."),
            None,
            occupied_rooms,
            people,
        )
        .await;
    } else {
        update_context_observation(
            state,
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
