use super::*;
use crate::integrations::psn::models::{
    AccountDevice, GameTitle, PlatformPresence, Profile, TrophyCounts, TrophySummary,
};

fn account() -> AccountSnapshot {
    AccountSnapshot {
        account_id: "12345".into(),
        devices: vec![AccountDevice {
            device_id: "lounge-console".into(),
            device_type: "PS5".into(),
            activation_type: "PRIMARY".into(),
            activation_date: Some("2026-01-01T00:00:00Z".into()),
        }],
        profile: Profile {
            online_id: "HavenPlayer".into(),
            is_plus: true,
        },
        trophies: TrophySummary {
            trophy_level: Some(123),
            progress: 42,
            earned_trophies: TrophyCounts {
                bronze: 10,
                silver: 4,
                gold: 2,
                platinum: 1,
            },
        },
        latest_trophy: None,
    }
}

#[test]
fn online_play_is_translated_into_read_only_haven_capabilities() {
    let presence = Presence {
        availability: "availableToPlay".into(),
        primary_platform_info: Some(PlatformPresence {
            online_status: "online".into(),
            platform: "PS5".into(),
            last_online_date: Some("2026-08-12T12:00:00Z".into()),
        }),
        game_title_info_list: vec![GameTitle {
            title_name: "Astro's Playroom".into(),
            launch_platform: "PS5".into(),
        }],
    };
    let devices = devices(&account(), &presence);
    let account_activity = &devices[0];
    let console = &devices[1];
    assert_eq!(account_activity.address, "psn:12345:account");
    assert_eq!(console.name, "PlayStation 5");
    assert!(console.address.starts_with("psn:12345:console:"));
    assert!(
        devices
            .iter()
            .flat_map(|device| &device.observations)
            .all(|value| !value.writable)
    );
    assert!(account_activity.observations.iter().any(|value| {
        value.kind == CapabilityKind::MediaTitle
            && value.value == CapabilityValue::Text("Astro's Playroom".into())
    }));
    assert!(!console.observations.iter().any(|value| {
        matches!(
            value.kind,
            CapabilityKind::MediaTitle | CapabilityKind::Connectivity
        )
    }));
}

#[test]
fn offline_presence_clears_stale_game_state_without_claiming_unavailability() {
    let presence = Presence {
        availability: "unavailable".into(),
        primary_platform_info: Some(PlatformPresence {
            online_status: "offline".into(),
            platform: "PS5".into(),
            last_online_date: None,
        }),
        game_title_info_list: vec![],
    };
    let values = devices(&account(), &presence).remove(0).observations;
    assert!(values.iter().any(|value| {
        value.kind == CapabilityKind::GenericBoolean
            && value.value == CapabilityValue::Boolean(false)
    }));
    assert!(values.iter().any(|value| {
        value.kind == CapabilityKind::MediaTitle
            && value.value == CapabilityValue::Text("Not playing".into())
    }));
}

#[test]
fn active_unregistered_platform_is_account_activity_not_a_fake_console() {
    let mut account = account();
    account.devices.clear();
    let presence = Presence {
        primary_platform_info: Some(PlatformPresence {
            online_status: "online".into(),
            platform: "ps4".into(),
            last_online_date: None,
        }),
        ..Presence::default()
    };
    let devices = devices(&account, &presence);
    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].address, "psn:12345:account");
    assert!(devices[0].observations.iter().any(|value| {
        value.name.as_deref() == Some("Active platform")
            && value.value == CapabilityValue::Text("PS4".into())
    }));
}

#[test]
fn invalid_trophy_levels_are_not_converted_to_recorded_zeroes() {
    let mut account = account();
    account.trophies.trophy_level = None;
    let values = devices(&account, &Presence::default())
        .remove(0)
        .observations;
    assert!(!values.iter().any(|value| {
        value.name.as_deref() == Some("Trophy level") && value.value == CapabilityValue::Number(0.0)
    }));
}

#[test]
fn two_ps5s_keep_distinct_stable_physical_identities() {
    let mut account = account();
    account.devices.push(AccountDevice {
        device_id: "bedroom-console".into(),
        device_type: "PS5".into(),
        activation_type: "PSN_GAME_V3".into(),
        activation_date: None,
    });
    let devices = devices(&account, &Presence::default());
    let consoles = &devices[1..];
    assert_eq!(consoles.len(), 2);
    assert_ne!(consoles[0].address, consoles[1].address);
    assert!(consoles.iter().all(|device| device.name.contains("·")));
    assert!(consoles.iter().all(|device| {
        !device.observations.iter().any(|value| {
            matches!(
                value.kind,
                CapabilityKind::MediaState | CapabilityKind::MediaTitle
            )
        })
    }));
}

#[test]
fn multiple_activation_records_collapse_to_one_physical_console() {
    let mut account = account();
    account.devices.push(AccountDevice {
        device_id: "lounge-console".into(),
        device_type: "PS5".into(),
        activation_type: "PSN_GAME_V3".into(),
        activation_date: Some("2026-02-01T00:00:00Z".into()),
    });
    let devices = devices(&account, &Presence::default());
    assert_eq!(devices.len(), 2);
    let console = &devices[1];
    assert_eq!(console.name, "PlayStation 5");
    assert_eq!(
        console
            .observations
            .iter()
            .filter(|value| value.name.as_deref() == Some("Registration types"))
            .count(),
        1
    );
    assert!(console.observations.iter().any(|value| {
        value.name.as_deref() == Some("Registration types")
            && value.value == CapabilityValue::Text("PRIMARY, PSN_GAME_V3".into())
    }));
    assert!(devices[0].observations.iter().any(|value| {
        value.name.as_deref() == Some("Registered consoles")
            && value.value == CapabilityValue::Number(1.0)
    }));
}
