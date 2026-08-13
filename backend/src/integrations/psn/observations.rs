use std::collections::{BTreeMap, BTreeSet};

use sha2::{Digest, Sha256};

use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};

use super::{AccountSnapshot, Presence};

pub struct PsnDevice {
    pub address: String,
    pub name: String,
    pub model: String,
    pub observations: Vec<ObservedCapability>,
}

#[derive(Default)]
struct ConsoleRegistration {
    device_id: String,
    platform: String,
    activation_types: BTreeSet<String>,
    activation_dates: BTreeSet<String>,
}

pub fn devices(account: &AccountSnapshot, presence: &Presence) -> Vec<PsnDevice> {
    let consoles = registered_consoles(account);
    let counts = consoles
        .iter()
        .fold(BTreeMap::new(), |mut counts, console| {
            *counts.entry(console.platform.clone()).or_insert(0_u64) += 1;
            counts
        });
    let mut output = vec![account_activity(account, presence, consoles.len())];
    output.extend(consoles.into_iter().map(|console| {
        let identity = console_identity(&console.device_id);
        let platform = &console.platform;
        let duplicate_platform = counts.get(platform).copied().unwrap_or(0) > 1;
        let name = if duplicate_platform {
            format!("{} · {}", platform_name(platform), &identity[..4])
        } else {
            platform_name(platform)
        };
        PsnDevice {
            address: format!("psn:{}:console:{identity}", account.account_id),
            name,
            model: platform.clone(),
            observations: console_observations(&console),
        }
    }));
    output
}

fn registered_consoles(account: &AccountSnapshot) -> Vec<ConsoleRegistration> {
    let mut consoles = BTreeMap::<String, ConsoleRegistration>::new();
    for device in &account.devices {
        let device_id = device.device_id.trim();
        if device_id.is_empty() {
            continue;
        }
        let console = consoles
            .entry(device_id.to_owned())
            .or_insert_with(|| ConsoleRegistration {
                device_id: device_id.to_owned(),
                platform: normalise_platform(&device.device_type),
                ..ConsoleRegistration::default()
            });
        if console.platform.is_empty() {
            console.platform = normalise_platform(&device.device_type);
        }
        if !device.activation_type.trim().is_empty() {
            console
                .activation_types
                .insert(device.activation_type.trim().to_owned());
        }
        if let Some(date) = device.activation_date.as_deref().map(str::trim)
            && !date.is_empty()
        {
            console.activation_dates.insert(date.to_owned());
        }
    }
    consoles.into_values().collect()
}

fn account_activity(
    account: &AccountSnapshot,
    presence: &Presence,
    registered_count: usize,
) -> PsnDevice {
    let primary = presence.primary_platform_info.as_ref();
    let online = primary.is_some_and(|value| value.online_status == "online");
    let title = online
        .then(|| presence.game_title_info_list.first())
        .flatten();
    let media_state = if title.is_some() {
        "playing"
    } else if online {
        "on"
    } else {
        "off"
    };
    let mut output = vec![
        boolean("Account online", CapabilityKind::GenericBoolean, online),
        text("Playback", CapabilityKind::MediaState, media_state),
        text(
            "Current game",
            CapabilityKind::MediaTitle,
            title.map_or("Not playing", |title| title.title_name.as_str()),
        ),
    ];
    if let Some(platform) = primary.map(|value| normalise_platform(&value.platform))
        && !platform.is_empty()
    {
        output.push(text(
            "Active platform",
            CapabilityKind::MediaSource,
            &platform,
        ));
    }
    output.extend(account_observations(account, registered_count as u64));
    if let Some(last_online) = primary.and_then(|value| value.last_online_date.as_deref()) {
        output.push(text("Last online", CapabilityKind::Timestamp, last_online));
    }
    PsnDevice {
        address: format!("psn:{}:account", account.account_id),
        name: format!("{} · PSN activity", account.profile.online_id),
        model: "PlayStation Network account".into(),
        observations: output,
    }
}

fn console_observations(console: &ConsoleRegistration) -> Vec<ObservedCapability> {
    let mut output = vec![
        text("Platform", CapabilityKind::Text, &console.platform),
        boolean("Registered", CapabilityKind::GenericBoolean, true),
    ];
    if !console.activation_types.is_empty() {
        output.push(text(
            "Registration types",
            CapabilityKind::Text,
            &console
                .activation_types
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(", "),
        ));
    }
    if let Some(activation_date) = console.activation_dates.last() {
        output.push(text(
            "Last registered at",
            CapabilityKind::Timestamp,
            activation_date,
        ));
    }
    output
}

fn console_identity(device_id: &str) -> String {
    hex::encode(Sha256::digest(device_id.as_bytes()))
}

fn account_observations(
    account: &AccountSnapshot,
    registered_count: u64,
) -> Vec<ObservedCapability> {
    let mut output = vec![
        text(
            "Online ID",
            CapabilityKind::Text,
            &account.profile.online_id,
        ),
        boolean(
            "PlayStation Plus",
            CapabilityKind::GenericBoolean,
            account.profile.is_plus,
        ),
        number(
            "Registered consoles",
            CapabilityKind::Count,
            registered_count as f64,
            None,
        ),
        number(
            "Trophy progress",
            CapabilityKind::Count,
            account.trophies.progress as f64,
            Some("%"),
        ),
        number(
            "Platinum trophies",
            CapabilityKind::Count,
            account.trophies.earned_trophies.platinum as f64,
            None,
        ),
        number(
            "Gold trophies",
            CapabilityKind::Count,
            account.trophies.earned_trophies.gold as f64,
            None,
        ),
        number(
            "Silver trophies",
            CapabilityKind::Count,
            account.trophies.earned_trophies.silver as f64,
            None,
        ),
        number(
            "Bronze trophies",
            CapabilityKind::Count,
            account.trophies.earned_trophies.bronze as f64,
            None,
        ),
    ];
    if let Some(level) = account.trophies.trophy_level {
        output.push(number(
            "Trophy level",
            CapabilityKind::Count,
            level as f64,
            None,
        ));
    }
    output
}

pub(super) fn normalise_platform(value: &str) -> String {
    match value.trim().to_ascii_uppercase().as_str() {
        "PS5" => "PS5".into(),
        "PS4" => "PS4".into(),
        "PS3" => "PS3".into(),
        "PSVITA" | "PS VITA" => "PSVita".into(),
        other => other.to_owned(),
    }
}

fn platform_name(platform: &str) -> String {
    match platform {
        "PS5" => "PlayStation 5".into(),
        "PS4" => "PlayStation 4".into(),
        "PS3" => "PlayStation 3".into(),
        "PSVita" => "PlayStation Vita".into(),
        other => format!("PlayStation {other}"),
    }
}

fn boolean(name: &str, kind: CapabilityKind, value: bool) -> ObservedCapability {
    observed(name, kind, CapabilityValue::Boolean(value), None)
}

fn text(name: &str, kind: CapabilityKind, value: &str) -> ObservedCapability {
    observed(name, kind, CapabilityValue::Text(value.into()), None)
}

fn number(name: &str, kind: CapabilityKind, value: f64, unit: Option<&str>) -> ObservedCapability {
    observed(
        name,
        kind,
        CapabilityValue::Number(value),
        unit.map(str::to_owned),
    )
}

fn observed(
    name: &str,
    kind: CapabilityKind,
    value: CapabilityValue,
    unit: Option<String>,
) -> ObservedCapability {
    ObservedCapability {
        name: Some(name.into()),
        kind,
        value,
        unit,
        writable: false,
        options: vec![],
    }
}

#[cfg(test)]
#[path = "observations_tests.rs"]
mod tests;
