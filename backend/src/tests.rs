
use super::*;
use axum::body::Body;
use axum::http::Request as HttpRequest;
use chrono::TimeZone;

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
fn context_timing_copy_comes_from_household_config() {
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
fn auth_roles_enforce_mutation_boundaries() {
    assert!(role_allows(
        &UserRole::Owner,
        &Method::DELETE,
        "/api/automations/1"
    ));
    assert!(role_allows(
        &UserRole::Member,
        &Method::POST,
        "/api/scenes/1/activate"
    ));
    assert!(!role_allows(
        &UserRole::Member,
        &Method::DELETE,
        "/api/automations/1"
    ));
    assert!(!role_allows(
        &UserRole::Member,
        &Method::POST,
        "/api/backups/restore"
    ));
    assert!(!role_allows(
        &UserRole::Member,
        &Method::POST,
        "/api/integrations/zigbee/network"
    ));
    assert!(!role_allows(
        &UserRole::Member,
        &Method::PUT,
        "/api/integrations/settings"
    ));
    assert!(!role_allows(
        &UserRole::Member,
        &Method::GET,
        "/api/integrations/zigbee/backup/export"
    ));
    assert!(!role_allows(
        &UserRole::Member,
        &Method::POST,
        "/api/integrations/zigbee/backup"
    ));
    assert!(role_allows(
        &UserRole::Member,
        &Method::GET,
        "/api/devices/device/firmware"
    ));
    assert!(!role_allows(
        &UserRole::Member,
        &Method::POST,
        "/api/devices/device/firmware"
    ));
    assert!(role_allows(&UserRole::Viewer, &Method::GET, "/api/home"));
    assert!(!role_allows(
        &UserRole::Member,
        &Method::PUT,
        "/api/cameras/camera/recording"
    ));
    assert!(!role_allows(
        &UserRole::Viewer,
        &Method::POST,
        "/api/context/mode"
    ));
}

#[test]
fn login_failure_window_discards_expired_attempts() {
    let now = Utc::now();
    let mut failures = VecDeque::from([
        now - Duration::seconds(301),
        now - Duration::seconds(20),
        now - Duration::seconds(10),
    ]);
    trim_login_failures(&mut failures, now, 300);
    assert_eq!(failures.len(), 2);
}

#[test]
fn device_diagnostics_surface_battery_signal_and_safety_issues() {
    let mut device = seed::seed().0.rooms[0].devices[0].clone();
    device.capabilities.extend([
        Capability {
            id: Uuid::new_v4(),
            kind: CapabilityKind::Battery,
            name: "Battery".into(),
            writable: false,
            unit: Some("%".into()),
            value: CapabilityValue::Number(8.0),
            state_class: Some(CapabilityStateClass::Measurement),
            options: vec![],
            constraints: None,
        },
        Capability {
            id: Uuid::new_v4(),
            kind: CapabilityKind::SignalStrength,
            name: "Signal".into(),
            writable: false,
            unit: Some("dBm".into()),
            value: CapabilityValue::Number(-82.0),
            state_class: Some(CapabilityStateClass::Measurement),
            options: vec![],
            constraints: None,
        },
        Capability {
            id: Uuid::new_v4(),
            kind: CapabilityKind::Smoke,
            name: "Smoke".into(),
            writable: false,
            unit: None,
            value: CapabilityValue::Boolean(true),
            state_class: None,
            options: vec![],
            constraints: None,
        },
    ]);
    let diagnostics = build_device_diagnostics(&device, Utc::now(), 180, Some("connected"));
    assert!(diagnostics.iter().any(|issue| issue.code == "low_battery"));
    assert!(diagnostics.iter().any(|issue| issue.code == "weak_signal"));
    assert!(diagnostics.iter().any(|issue| issue.code == "smoke"));
    assert!(diagnostics.iter().all(|issue| issue.code != "healthy"));
}

#[test]
fn healthy_device_receives_a_quiet_positive_diagnostic() {
    let mut device = seed::seed().0.rooms[0].devices[0].clone();
    device.available = true;
    device.metadata.last_seen = Some(Utc::now());
    let diagnostics = build_device_diagnostics(&device, Utc::now(), 180, Some("connected"));
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "healthy");
    assert_eq!(diagnostics[0].severity, DeviceDiagnosticSeverity::Info);
}

#[test]
fn certification_never_presents_virtual_hardware_as_verified() {
    let mut device = seed::seed().0.rooms[0].devices[0].clone();
    device.metadata.integration = Some("virtual".into());
    device.metadata.protocol = Some("virtual".into());
    let certification = build_device_certification(&device, "Lounge".into(), &[], false, false);
    assert_eq!(certification.state, DeviceCertificationState::TestOnly);
    assert!(certification.checks.iter().any(|check| {
        check.id == "identity" && check.status == CertificationCheckStatus::NotApplicable
    }));
}

#[test]
fn physical_certification_requires_observed_event_history_and_automation_evidence() {
    let mut device = seed::seed().0.rooms[0].devices[0].clone();
    device.metadata.integration = Some("matter".into());
    device.metadata.protocol = Some("matter".into());
    device.metadata.manufacturer = Some("Test maker".into());
    device.metadata.model = Some("Test sensor".into());
    let event = DeviceTimelineEvent {
        id: Uuid::new_v4(),
        device_id: device.id,
        event_type: "device_state_changed".into(),
        capability_id: device.capabilities.first().map(|capability| capability.id),
        capability_name: None,
        value: device
            .capabilities
            .first()
            .map(|capability| capability.value.clone()),
        source: "matter".into(),
        timestamp: Utc::now(),
    };
    let certification = build_device_certification(&device, "Lounge".into(), &[event], true, true);
    assert_ne!(certification.state, DeviceCertificationState::Blocked);
    assert!(certification.checks.iter().any(|check| {
        check.id == "telemetry" && check.status == CertificationCheckStatus::Passed
    }));
    assert!(certification.checks.iter().any(|check| {
        check.id == "automation" && check.status == CertificationCheckStatus::Passed
    }));
}

#[test]
fn device_relationships_include_capability_rules_and_scene_actions() {
    let device = seed::seed().0.rooms[0].devices[0].clone();
    let capability_id = device.capabilities[0].id;
    let scene_id = Uuid::new_v4();
    let scene = Scene {
        id: scene_id,
        name: "Device scene".into(),
        icon: "sparkles".into(),
        actions: vec![SceneAction {
            device_id: device.id,
            capability_id,
            value: device.capabilities[0].value.clone(),
        }],
    };
    let automations = [
        Automation {
            id: Uuid::new_v4(),
            name: "Observe device".into(),
            enabled: true,
            trigger: AutomationTrigger::CapabilityChanged { capability_id },
            conditions: vec![],
            actions: vec![],
            cooldown_seconds: 30,
            policy: AutomationPolicy::default(),
            last_run: None,
        },
        Automation {
            id: Uuid::new_v4(),
            name: "Run scene".into(),
            enabled: true,
            trigger: AutomationTrigger::Manual,
            conditions: vec![],
            actions: vec![AutomationAction::ActivateScene { scene_id }],
            cooldown_seconds: 30,
            policy: AutomationPolicy::default(),
            last_run: None,
        },
    ];
    let scene_ids = related_scene_ids(&device, &[scene]);
    let automation_ids =
        related_automation_ids(&device, &automations, &scene_ids.iter().copied().collect());
    assert_eq!(scene_ids, vec![scene_id]);
    assert_eq!(automation_ids.len(), 2);
}

#[test]
fn backup_validation_rejects_dangling_scene_actions() {
    let (home, mut scenes, automations) = seed::seed();
    scenes[0].actions[0].device_id = Uuid::new_v4();
    let bundle = BackupBundle {
        format: "haven-backup".into(),
        version: 1,
        created_at: Utc::now(),
        snapshot: storage::PlatformSnapshot {
            home,
            scenes,
            automations,
            runs: VecDeque::new(),
            notifications: VecDeque::new(),
            activity: VecDeque::new(),
            context: None,
            calendar: vec![],
            todos: vec![],
            scene_restore_points: HashMap::new(),
            certifications: VecDeque::new(),
            pending_automations: VecDeque::new(),
        },
        history: vec![],
    };
    assert_eq!(
        validate_backup(&bundle),
        Err(StatusCode::UNPROCESSABLE_ENTITY)
    );
}

#[test]
fn session_cookie_parser_ignores_unrelated_cookies() {
    let request = HttpRequest::builder()
        .header(
            header::COOKIE,
            "theme=dark; haven_session=secret-token; locale=en",
        )
        .body(Body::empty())
        .expect("valid request");
    assert_eq!(session_token(&request), Some("secret-token"));

    let unrelated = HttpRequest::builder()
        .header(header::COOKIE, "theme=dark")
        .body(Body::empty())
        .expect("valid request");
    assert_eq!(session_token(&unrelated), None);
}

#[test]
fn generated_argon2_passwords_verify() {
    let salt =
        SaltString::encode_b64(b"a sufficiently long salt").expect("valid deterministic test salt");
    let hash = Argon2::default()
        .hash_password(b"correct horse battery staple", &salt)
        .expect("hash password")
        .to_string();
    let parsed = PasswordHash::new(&hash).expect("parse password hash");
    assert!(
        Argon2::default()
            .verify_password(b"correct horse battery staple", &parsed)
            .is_ok()
    );
    assert!(
        Argon2::default()
            .verify_password(b"wrong password", &parsed)
            .is_err()
    );
}

#[test]
fn context_grace_period_is_human_readable() {
    assert_eq!(quiet_period_label(10), "10 seconds");
    assert_eq!(quiet_period_label(60), "1 minute");
    assert_eq!(quiet_period_label(900), "15 minutes");
}
#[test]
fn native_devices_only_expire_after_the_hot_reloadable_timeout() {
    let now = Utc::now();
    assert!(!is_device_stale(now - Duration::seconds(179), now, 180));
    assert!(is_device_stale(now - Duration::seconds(181), now, 180));
}
fn automation(enabled: bool) -> Automation {
    let id = Uuid::new_v4();
    Automation {
        id,
        name: "Humidity fan".into(),
        enabled,
        trigger: AutomationTrigger::NumericAbove {
            capability_id: id,
            value: 70.0,
        },
        actions: vec![AutomationAction::SetCapability {
            device_id: Uuid::new_v4(),
            capability_id: Uuid::new_v4(),
            value: CapabilityValue::Boolean(true),
        }],
        conditions: vec![],
        cooldown_seconds: 300,
        policy: AutomationPolicy::default(),
        last_run: None,
    }
}

#[test]
fn hysteresis_requires_a_real_reset_before_threshold_retriggers() {
    let mut automation = automation(true);
    automation.policy.hysteresis = 2.0;
    automation.policy.for_seconds = 30;
    let capability_id = match automation.trigger {
        AutomationTrigger::NumericAbove { capability_id, .. } => capability_id,
        _ => panic!("numeric trigger"),
    };
    let mut memory = AutomationTriggerMemory::default();

    assert!(
        policy_trigger_candidate(
            &automation,
            capability_id,
            &CapabilityValue::Number(69.0),
            &CapabilityValue::Number(71.0),
            &mut memory,
        )
        .is_some()
    );
    assert!(
        policy_trigger_candidate(
            &automation,
            capability_id,
            &CapabilityValue::Number(71.0),
            &CapabilityValue::Number(69.0),
            &mut memory,
        )
        .is_none()
    );
    assert!(
        policy_trigger_candidate(
            &automation,
            capability_id,
            &CapabilityValue::Number(69.0),
            &CapabilityValue::Number(71.0),
            &mut memory,
        )
        .is_none()
    );
    assert!(
        policy_trigger_candidate(
            &automation,
            capability_id,
            &CapabilityValue::Number(71.0),
            &CapabilityValue::Number(67.0),
            &mut memory,
        )
        .is_none()
    );
    assert!(
        policy_trigger_candidate(
            &automation,
            capability_id,
            &CapabilityValue::Number(67.0),
            &CapabilityValue::Number(71.0),
            &mut memory,
        )
        .is_some()
    );
}

#[test]
fn durable_delay_resumes_from_its_original_deadline() {
    let past = Utc::now() - Duration::seconds(5);
    let completed =
        action_with_remaining_deadline(&AutomationAction::Delay { seconds: 30 }, Some(past));
    assert!(matches!(completed, AutomationAction::Delay { seconds: 0 }));

    let waiting = action_with_remaining_deadline(
        &AutomationAction::WaitUntil {
            condition: AutomationCondition::HouseholdMode {
                mode: HouseholdMode::Away,
            },
            timeout_seconds: 60,
        },
        Some(Utc::now() + Duration::seconds(10)),
    );
    assert!(matches!(
        waiting,
        AutomationAction::WaitUntil {
            timeout_seconds: 9 | 10,
            ..
        }
    ));
}
#[test]
fn humidity_threshold_triggers_fan() {
    let a = automation(true);
    assert!(trigger_matches(
        &a.trigger,
        a.enabled,
        a.id,
        &CapabilityValue::Number(69.0),
        &CapabilityValue::Number(71.0)
    ));
    assert!(!trigger_matches(
        &a.trigger,
        a.enabled,
        a.id,
        &CapabilityValue::Number(71.0),
        &CapabilityValue::Number(72.0)
    ));
}
#[test]
fn disabled_automation_does_not_run() {
    let a = automation(false);
    assert!(!trigger_matches(
        &a.trigger,
        a.enabled,
        a.id,
        &CapabilityValue::Number(60.0),
        &CapabilityValue::Number(80.0)
    ));
}
#[test]
fn boolean_edges_only_fire_on_the_requested_transition() {
    let id = Uuid::new_v4();
    let trigger = AutomationTrigger::BooleanBecameTrue { capability_id: id };
    assert!(trigger_matches(
        &trigger,
        true,
        id,
        &CapabilityValue::Boolean(false),
        &CapabilityValue::Boolean(true)
    ));
    assert!(!trigger_matches(
        &trigger,
        true,
        id,
        &CapabilityValue::Boolean(true),
        &CapabilityValue::Boolean(true)
    ));
}
#[test]
fn repeated_device_events_trigger_every_time() {
    let id = Uuid::new_v4();
    let trigger = AutomationTrigger::EventReceived {
        capability_id: id,
        value: Some("double_press".into()),
    };
    assert!(trigger_matches(
        &trigger,
        true,
        id,
        &CapabilityValue::Text("double_press".into()),
        &CapabilityValue::Text("double_press".into())
    ));
    assert!(!trigger_matches(
        &trigger,
        true,
        id,
        &CapabilityValue::Text("double_press".into()),
        &CapabilityValue::Text("long_press".into())
    ));
}

#[test]
fn camera_detection_trigger_matches_camera_kind_and_detection() {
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

    assert!(camera_event_trigger_matches(&trigger, true, &event));
    assert!(!camera_event_trigger_matches(&trigger, false, &event));
    assert!(!camera_event_trigger_matches(
        &AutomationTrigger::CameraEvent {
            camera_id: Some("front-door".into()),
            kind: None,
            detection: Some(CameraDetectionKind::Person),
        },
        true,
        &event,
    ));
    assert!(!camera_event_trigger_matches(
        &AutomationTrigger::CameraEvent {
            camera_id: None,
            kind: None,
            detection: Some(CameraDetectionKind::Vehicle),
        },
        true,
        &event,
    ));
}

#[test]
fn media_playback_trigger_only_matches_real_state_edges() {
    let session = MediaSession {
        id: "session".into(),
        user_name: Some("Luna".into()),
        device_name: "Apple TV".into(),
        client: "Jellyfin tvOS".into(),
        state: MediaPlaybackState::Playing,
        item_id: Some("movie".into()),
        title: Some("Arrival".into()),
        series_name: None,
        season_name: None,
        media_type: Some("Movie".into()),
        position_seconds: Some(30),
        duration_seconds: Some(600),
        last_activity: Some(Utc::now()),
        supports_remote_control: true,
    };
    let trigger = AutomationTrigger::MediaPlayback {
        device_name: Some("apple tv".into()),
        state: MediaPlaybackState::Playing,
    };

    assert!(media_trigger_matches(
        &trigger,
        true,
        &session,
        &MediaPlaybackState::Stopped,
    ));
    assert!(!media_trigger_matches(
        &trigger,
        true,
        &session,
        &MediaPlaybackState::Playing,
    ));
    assert!(!media_trigger_matches(
        &trigger,
        false,
        &session,
        &MediaPlaybackState::Stopped,
    ));
}

#[test]
fn scene_restore_points_capture_previous_values_instead_of_scene_targets() {
    let (home, scenes, _) = seed::seed();
    let scene = scenes
        .iter()
        .find(|scene| scene.name == "Movie Night")
        .expect("seeded movie scene");
    let restore = scene_restore_actions(&home, scene);
    assert_eq!(restore.len(), scene.actions.len());
    for action in &restore {
        let current = home
            .rooms
            .iter()
            .flat_map(|room| &room.devices)
            .find(|device| device.id == action.device_id)
            .and_then(|device| {
                device
                    .capabilities
                    .iter()
                    .find(|capability| capability.id == action.capability_id)
            })
            .expect("scene capability exists");
        assert_eq!(action.value, current.value);
    }
    assert!(valid_restore_key("media_lounge"));
    assert!(!valid_restore_key("media lounge"));
}

#[test]
fn solar_condition_tracks_real_sunset_instead_of_a_fixed_hour() {
    let household = config::HouseholdConfig {
        latitude: Some(51.5074),
        longitude: Some(-0.1278),
        ..Default::default()
    };
    let midday = Utc
        .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
        .single()
        .expect("valid midday");
    let night = Utc
        .with_ymd_and_hms(2026, 8, 9, 22, 0, 0)
        .single()
        .expect("valid night");
    assert!(!sun_below_horizon(&household, midday, 0));
    assert!(sun_below_horizon(&household, night, 0));
}
#[test]
fn capability_comparisons_apply_a_minimum_margin() {
    assert!(capability_comparison_matches(
        19.5,
        &ComparisonOperator::LessThan,
        22.0,
        2.0
    ));
    assert!(!capability_comparison_matches(
        20.5,
        &ComparisonOperator::LessThan,
        22.0,
        2.0
    ));
    assert!(capability_comparison_matches(
        24.5,
        &ComparisonOperator::GreaterThan,
        22.0,
        2.0
    ));
}
#[test]
fn capability_comparison_equality_uses_margin_as_tolerance() {
    assert!(capability_comparison_matches(
        21.8,
        &ComparisonOperator::Equal,
        22.0,
        0.25
    ));
    assert!(capability_comparison_matches(
        21.5,
        &ComparisonOperator::NotEqual,
        22.0,
        0.25
    ));
    assert!(!capability_comparison_matches(
        21.5,
        &ComparisonOperator::LessThan,
        22.0,
        f64::NAN
    ));
}
#[test]
fn household_mode_triggers_only_fire_on_the_requested_transition() {
    let trigger = AutomationTrigger::HouseholdModeChanged {
        mode: HouseholdMode::Away,
    };
    assert!(household_mode_trigger_matches(
        &trigger,
        true,
        &HouseholdMode::Home,
        &HouseholdMode::Away
    ));
    assert!(!household_mode_trigger_matches(
        &trigger,
        true,
        &HouseholdMode::Night,
        &HouseholdMode::Home
    ));
    assert!(!household_mode_trigger_matches(
        &trigger,
        false,
        &HouseholdMode::Home,
        &HouseholdMode::Away
    ));
    assert!(!household_mode_trigger_matches(
        &trigger,
        true,
        &HouseholdMode::Away,
        &HouseholdMode::Away
    ));
}
#[test]
fn seeded_away_routine_is_not_suppressed_by_a_cooldown() {
    let automation = seed::seed()
        .2
        .into_iter()
        .find(|automation| automation.name == "No one home")
        .expect("seeded away automation");
    assert_eq!(automation.cooldown_seconds, 0);
    assert!(!automation.actions.is_empty());
}
#[test]
fn conditions_prevent_unrelated_execution() {
    let a = automation(true);
    assert!(!trigger_matches(
        &a.trigger,
        a.enabled,
        Uuid::new_v4(),
        &CapabilityValue::Number(60.0),
        &CapabilityValue::Number(80.0)
    ));
}
#[test]
fn humidity_sensor_suggests_real_two_way_fan_automation() {
    let home = seed::seed().0;
    let humidity_device = home
        .rooms
        .iter()
        .find(|room| room.name == "Bathroom")
        .and_then(|room| {
            room.devices.iter().find(|device| {
                device
                    .capabilities
                    .iter()
                    .any(|capability| capability.kind == CapabilityKind::Humidity)
            })
        })
        .expect("bathroom humidity sensor");
    let suggestions = automation_suggestions_for_device(&home, humidity_device.id);
    assert!(
        suggestions
            .iter()
            .any(|suggestion| suggestion.key == "humidity_fan")
    );
    let automations = automation_inputs_for_device(&home, humidity_device.id, "humidity_fan")
        .expect("humidity fan rules");
    assert_eq!(automations.len(), 2);
    assert!(matches!(
        automations[0].trigger,
        AutomationTrigger::NumericAbove { value: 70.0, .. }
    ));
    assert!(matches!(
        automations[1].trigger,
        AutomationTrigger::NumericBelow { value: 60.0, .. }
    ));
}

#[test]
fn irrelevant_device_does_not_receive_unsafe_automation_suggestions() {
    let home = seed::seed().0;
    let device = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .find(|device| device.capabilities.is_empty())
        .map(|device| device.id)
        .unwrap_or_else(Uuid::new_v4);
    assert!(automation_suggestions_for_device(&home, device).is_empty());
}

#[test]
fn automation_packs_install_only_when_real_capability_requirements_exist() {
    let (home, scenes, _) = seed::seed();
    let bathroom = automation_pack_inputs(&home, &scenes, "bathroom_ventilation")
        .expect("seed bathroom has humidity and fan capabilities");
    assert_eq!(bathroom.len(), 2);
    assert!(automation_pack_inputs(&home, &scenes, "away_shutdown").is_ok());
    assert!(automation_pack_inputs(&home, &scenes, "outside_air").is_ok());
    assert!(automation_pack_inputs(&home, &scenes, "leak_response").is_err());
    assert!(automation_pack_inputs(&home, &scenes, "laundry_finished").is_err());
}
#[test]
fn multiple_conditions_must_all_match() {
    let home = seed::seed().0;
    let capabilities = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .flat_map(|device| &device.capabilities)
        .filter_map(|capability| {
            capability
                .value
                .number()
                .map(|value| (capability.id, value))
        })
        .take(2)
        .collect::<Vec<_>>();
    let matching = capabilities
        .iter()
        .map(|(id, value)| AutomationCondition::Comparison {
            capability_id: *id,
            operator: ComparisonOperator::GreaterThan,
            value: CapabilityValue::Number(value - 1.0),
        })
        .collect::<Vec<_>>();
    let value_matches = |conditions: &[AutomationCondition]| {
        conditions.iter().all(|condition| match condition {
            AutomationCondition::Comparison {
                capability_id,
                value: CapabilityValue::Number(right),
                ..
            } => home
                .rooms
                .iter()
                .flat_map(|room| &room.devices)
                .flat_map(|device| &device.capabilities)
                .find(|capability| capability.id == *capability_id)
                .and_then(|capability| capability.value.number())
                .is_some_and(|left| left > *right),
            _ => false,
        })
    };
    assert!(value_matches(&matching));
    let mut blocked = matching;
    if let AutomationCondition::Comparison { value, .. } = &mut blocked[1] {
        *value = CapabilityValue::Number(f64::MAX);
    }
    assert!(!value_matches(&blocked));
}
#[test]
fn recent_run_provides_loop_protection() {
    let mut a = automation(true);
    let now = Utc::now();
    a.last_run = Some(now - Duration::seconds(10));
    assert!(automation_in_cooldown(&a, now));
    a.last_run = Some(now - Duration::seconds(301));
    assert!(!automation_in_cooldown(&a, now));
}

#[test]
fn media_preset_builds_sunset_restore_and_camera_attention_routines() {
    let movie_scene = Uuid::new_v4();
    let attention_scene = Uuid::new_v4();
    let inputs = media_automation_preset_inputs(
        &MediaAutomationPresetInput {
            scene_id: movie_scene,
            attention_scene_id: Some(attention_scene),
            device_name: Some("Apple TV".into()),
            camera_id: Some("balcony-camera".into()),
        },
        Some("Apple TV".into()),
        true,
    );
    assert_eq!(inputs.len(), 3);
    assert!(matches!(
        inputs[0].conditions.as_slice(),
        [AutomationCondition::SunBelowHorizon { offset_minutes: 0 }]
    ));
    assert!(matches!(
        inputs[0].actions.as_slice(),
        [AutomationAction::ActivateSceneWithRestore { scene_id, restore_key }]
            if *scene_id == movie_scene && restore_key == "media_appletv"
    ));
    assert!(matches!(
        inputs[1].actions.as_slice(),
        [AutomationAction::RestoreScene { restore_key }]
            if restore_key == "media_appletv"
    ));
    assert!(inputs[2].actions.iter().any(|action| matches!(
        action,
        AutomationAction::ControlMedia {
            command: MediaControlAction::Pause,
            ..
        }
    )));
    assert!(inputs[2].actions.iter().any(|action| matches!(
        action,
        AutomationAction::ActivateScene { scene_id } if *scene_id == attention_scene
    )));
    assert_eq!(inputs[2].cooldown_seconds, 60);
}
#[test]
fn maps_haven_commands_to_zigbee2mqtt_payload_values() {
    assert_eq!(
        zigbee2mqtt_command(&CapabilityKind::Switch, &CapabilityValue::Boolean(true)),
        Some(("state", serde_json::json!("ON")))
    );
    assert_eq!(
        zigbee2mqtt_command(&CapabilityKind::Brightness, &CapabilityValue::Number(50.0)),
        Some(("brightness", serde_json::json!(127.0)))
    );
    assert!(
        zigbee2mqtt_command(&CapabilityKind::Temperature, &CapabilityValue::Number(20.0)).is_none()
    );
    assert_eq!(
        zigbee2mqtt_command(
            &CapabilityKind::CoverPosition,
            &CapabilityValue::Number(75.0)
        ),
        Some(("position", serde_json::json!(75.0)))
    );
    assert_eq!(
        zigbee2mqtt_command(&CapabilityKind::Lock, &CapabilityValue::Boolean(true)),
        Some(("state", serde_json::json!("LOCK")))
    );
    assert_eq!(
        zigbee2mqtt_command(
            &CapabilityKind::FanOscillating,
            &CapabilityValue::Boolean(true)
        ),
        Some(("oscillation", serde_json::json!("ON")))
    );
    assert_eq!(
        zigbee2mqtt_command(
            &CapabilityKind::FanPercentage,
            &CapabilityValue::Number(65.0)
        ),
        Some(("percentage", serde_json::json!(65.0)))
    );
    assert_eq!(
        zigbee2mqtt_command(
            &CapabilityKind::TargetHumidity,
            &CapabilityValue::Number(55.0)
        ),
        Some(("target_humidity", serde_json::json!(55.0)))
    );
}

#[test]
fn energy_overview_includes_generation_storage_and_load_breakdowns() {
    let mut home = seed::seed().0;
    seed::ensure_energy_devices(&mut home);
    let overview = build_energy_overview(&home);
    assert!(
        overview
            .sources
            .iter()
            .any(|source| source.role == EnergyRole::Solar)
    );
    assert!(
        overview
            .sources
            .iter()
            .any(|source| source.role == EnergyRole::Battery)
    );
    assert!(!overview.devices.is_empty());
    assert!(!overview.rooms.is_empty());
    assert!(overview.home_consumption_w > 0.0);
    assert!(overview.battery_charge_percent.is_some());
    let device_total = overview
        .devices
        .iter()
        .map(|device| device.power_w)
        .sum::<f64>();
    assert!((device_total - overview.home_consumption_w).abs() < 0.01);
}

#[test]
fn energy_overview_normalizes_power_units() {
    let mut home = seed::seed().0;
    seed::ensure_energy_devices(&mut home);
    let grid = home
        .rooms
        .iter_mut()
        .flat_map(|room| &mut room.devices)
        .find(|device| device.metadata.energy_role == Some(EnergyRole::Grid))
        .expect("grid meter");
    let power = grid
        .capabilities
        .iter_mut()
        .find(|capability| capability.kind == CapabilityKind::Power)
        .expect("grid power");
    power.unit = Some("kW".into());
    power.value = CapabilityValue::Number(1.5);
    let overview = build_energy_overview(&home);
    assert_eq!(overview.grid_import_w, 1_500.0);
}

#[test]
fn unclaimed_poe_ports_feed_energy_without_becoming_devices() {
    let home = seed::seed().0;
    let room = home.rooms[0].clone();
    let load = PoeEnergyLoad {
        id: Uuid::new_v4(),
        address: "unifi-poe:switch:1".into(),
        name: "Balcony camera".into(),
        power_w: 4.2,
        room_id: room.id,
        room_name: room.name.clone(),
    };
    let overview = build_energy_overview_with_poe(&home, &[load]);
    assert!(
        overview
            .devices
            .iter()
            .any(|device| device.name == "Balcony camera" && device.power_w == 4.2)
    );
    assert!(
        overview
            .rooms
            .iter()
            .any(|energy_room| energy_room.id == room.id && energy_room.power_w >= 4.2)
    );
}

#[test]
fn claimed_unifi_power_readings_refresh_availability_heartbeat() {
    let mut home = seed::seed().0;
    let device = &mut home.rooms[0].devices[0];
    let device_id = device.id;
    let power_id = Uuid::new_v4();
    device.available = false;
    device.metadata.address = Some("unifi-poe:switch:1".into());
    device.metadata.last_seen = Utc.with_ymd_and_hms(2026, 8, 9, 10, 0, 0).single();
    device.capabilities.push(Capability {
        id: power_id,
        kind: CapabilityKind::Power,
        name: "Power".into(),
        writable: false,
        unit: Some("W".into()),
        value: CapabilityValue::Number(2.1),
        state_class: Some(CapabilityStateClass::Measurement),
        options: vec![],
        constraints: None,
    });
    let observed_at = Utc
        .with_ymd_and_hms(2026, 8, 9, 12, 0, 0)
        .single()
        .expect("valid observation time");

    let target = refresh_claimed_unifi_heartbeat(&mut home, "unifi-poe:switch:1", observed_at)
        .expect("claimed UniFi port");

    assert_eq!(target.0, device_id);
    assert_eq!(target.1, Some(power_id));
    assert!(
        target.2,
        "unavailable device should be reported as recovered"
    );
    let refreshed = &home.rooms[0].devices[0];
    assert!(refreshed.available);
    assert_eq!(refreshed.metadata.last_seen, Some(observed_at));
}

#[test]
fn recovered_device_clears_only_its_resolved_unavailable_activity() {
    let entry = |title: &str| ActivityEntry {
        id: Uuid::new_v4(),
        kind: "system".into(),
        title: title.into(),
        reason: "No update arrived for 180 seconds.".into(),
        outcome: "Waiting for a fresh reading.".into(),
        created_at: Utc::now(),
    };
    let mut activity = VecDeque::from([
        entry("UniFi PoE · Port 1 is unavailable"),
        entry("UniFi PoE · Port 6 is unavailable"),
        entry("Movie Night activated"),
    ]);

    remove_resolved_unavailable_activity(&mut activity, "UniFi PoE · Port 1");

    assert_eq!(activity.len(), 2);
    assert!(
        activity
            .iter()
            .all(|entry| entry.title != "UniFi PoE · Port 1 is unavailable")
    );
    assert!(
        activity
            .iter()
            .any(|entry| entry.title == "UniFi PoE · Port 6 is unavailable")
    );
}

#[test]
fn virtual_engine_preserves_power_reported_by_physical_integrations() {
    let mut home = seed::seed().0;
    seed::ensure_energy_devices(&mut home);
    let device = home
        .rooms
        .iter_mut()
        .flat_map(|room| &mut room.devices)
        .find(|device| device.metadata.energy_role == Some(EnergyRole::Load))
        .expect("seeded load device");
    device.metadata.integration = Some("unifi".into());
    let power = device
        .capabilities
        .iter_mut()
        .find(|capability| capability.kind == CapabilityKind::Power)
        .expect("load power capability");
    power.value = CapabilityValue::Number(13.4);

    assert!(!device_is_virtual(device));
    assert_eq!(load_power_for_virtual_balance(device, 12.0), 13.4);
}

#[tokio::test]
async fn unifi_client_authenticates_and_reads_poe_statistics() {
    async fn devices(headers: HeaderMap) -> Json<serde_json::Value> {
        assert_eq!(
            headers
                .get("x-api-key")
                .and_then(|value| value.to_str().ok()),
            Some("test-key")
        );
        Json(serde_json::json!({"data":[{
            "mac":"AA:BB:CC:DD:EE:FF",
            "name":"Office Switch",
            "port_table":[{"port_idx":4,"name":"Office AP","poe_power":"7.25"}]
        }]}))
    }
    async fn clients(headers: HeaderMap) -> Json<serde_json::Value> {
        assert_eq!(
            headers
                .get("x-api-key")
                .and_then(|value| value.to_str().ok()),
            Some("test-key")
        );
        Json(serde_json::json!({"data":[{
            "mac":"00:11:22:33:44:55",
            "hostname":"Office Mac",
            "is_wired":true
        }]}))
    }
    async fn protect(headers: HeaderMap) -> Json<serde_json::Value> {
        assert_eq!(
            headers
                .get("x-api-key")
                .and_then(|value| value.to_str().ok()),
            Some("test-key")
        );
        Json(serde_json::json!({"cameras":[{
            "id":"camera-1","name":"Office Camera","marketName":"G5 Flex",
            "isConnected":true,"channels":[{"id":0,"name":"High","width":2688,"height":1512,"fps":30}]
        }]}))
    }
    let app = Router::new()
        .route("/proxy/network/api/s/default/stat/device", get(devices))
        .route("/proxy/network/api/s/default/stat/sta", get(clients))
        .route("/proxy/protect/api/bootstrap", get(protect));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("test listener");
    let address = listener.local_addr().expect("listener address");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("test server");
    });
    let config = config::UnifiConfig {
        enabled: true,
        base_url: format!("http://{address}"),
        api_key: "test-key".into(),
        verify_tls: true,
        ..config::UnifiConfig::default()
    };
    let snapshot = fetch_unifi_snapshot(&config).await.expect("UniFi snapshot");
    assert_eq!(snapshot.readings.len(), 1);
    assert_eq!(snapshot.readings[0].name, "Office AP");
    assert_eq!(snapshot.readings[0].power_w, 7.25);
    assert_eq!(snapshot.network.devices.len(), 1);
    assert_eq!(snapshot.network.clients[0].name, "Office Mac");
    assert_eq!(snapshot.cameras[0].name, "Office Camera");
    assert_eq!(snapshot.protect_status, "connected");
}

#[tokio::test]
async fn unifi_session_cache_reuses_one_controller_login() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    async fn login(State(logins): State<Arc<AtomicUsize>>) -> StatusCode {
        logins.fetch_add(1, Ordering::SeqCst);
        StatusCode::OK
    }

    let logins = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route("/api/auth/login", post(login))
        .with_state(logins.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("test listener");
    let address = listener.local_addr().expect("listener address");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("test server");
    });
    let config = config::UnifiConfig {
        enabled: true,
        base_url: format!("http://{address}"),
        username: "haven".into(),
        password: "secret".into(),
        verify_tls: true,
        ..config::UnifiConfig::default()
    };
    let cache = Mutex::new(None);

    cached_authenticated_unifi_client(&cache, &config)
        .await
        .expect("first session");
    cached_authenticated_unifi_client(&cache, &config)
        .await
        .expect("reused session");

    assert_eq!(logins.load(Ordering::SeqCst), 1);
}

#[test]
fn cleaner_commands_translate_to_domain_state_transitions() {
    assert_eq!(
        cleaner_state_for_command(
            &CapabilityKind::VacuumCommand,
            &CapabilityValue::Text("start".into()),
        ),
        Some((CapabilityKind::VacuumState, "cleaning"))
    );
    assert_eq!(
        cleaner_state_for_command(
            &CapabilityKind::VacuumAreas,
            &CapabilityValue::TextList(vec!["Lounge".into(), "Kitchen".into()]),
        ),
        Some((CapabilityKind::VacuumState, "cleaning"))
    );
    assert_eq!(
        cleaner_state_for_command(
            &CapabilityKind::LawnMowerCommand,
            &CapabilityValue::Text("dock".into()),
        ),
        Some((CapabilityKind::LawnMowerState, "returning"))
    );
    assert_eq!(
        cleaner_state_for_command(
            &CapabilityKind::VacuumCommand,
            &CapabilityValue::Text("locate".into()),
        ),
        None
    );
}

#[test]
fn away_routine_starts_the_robot_cleaner() {
    let (home, _, automations) = seed::seed();
    let cleaner = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .find(|device| device.name == "Robot Cleaner")
        .expect("seeded robot cleaner");
    let command = cleaner
        .capabilities
        .iter()
        .find(|capability| capability.kind == CapabilityKind::VacuumCommand)
        .expect("vacuum command capability");
    let away = automations
        .iter()
        .find(|automation| automation.name == "No one home")
        .expect("away automation");

    assert!(away.actions.iter().any(|action| matches!(
        action,
        AutomationAction::SetCapability { device_id, capability_id, value }
            if *device_id == cleaner.id
                && *capability_id == command.id
                && value == &CapabilityValue::Text("start".into())
    )));
}

#[test]
fn standard_gatt_environmental_values_decode_to_core_capabilities() {
    let device = config::BluetoothGattDeviceConfig::default();
    let uuid =
        Uuid::parse_str("00002a6e-0000-1000-8000-00805f9b34fb").expect("standard temperature UUID");
    let codec = bluetooth_gatt_codec(uuid, &device).expect("standard codec");
    let observation =
        decode_bluetooth_gatt_value(&2_215_i16.to_le_bytes(), &codec).expect("temperature value");
    assert_eq!(observation.kind, CapabilityKind::Temperature);
    assert!(
        observation
            .value
            .number()
            .is_some_and(|value| (value - 22.15).abs() < 1e-9)
    );
    assert_eq!(observation.unit.as_deref(), Some("°C"));
}

#[test]
fn custom_gatt_codec_round_trips_writable_numbers() {
    let codec = config::BluetoothGattCharacteristicConfig {
        uuid: "00000000-0000-0000-0000-000000000001".into(),
        kind: CapabilityKind::Brightness,
        format: config::BluetoothGattValueFormat::Uint16Le,
        scale: 0.1,
        offset: -10.0,
        unit: "%".into(),
        writable: true,
    };
    let bytes = encode_bluetooth_gatt_value(&CapabilityValue::Number(42.0), &codec)
        .expect("encoded GATT value");
    let decoded = decode_bluetooth_gatt_value(&bytes, &codec).expect("decoded GATT value");
    assert_eq!(decoded.value, CapabilityValue::Number(42.0));
    assert!(decoded.writable);
}

#[test]
fn notification_routes_respect_quiet_hours_but_never_silence_critical_alerts() {
    let delivery = config::BrrrConfig::default();
    let household = config::HouseholdConfig {
        quiet_hours_start: 22,
        quiet_hours_end: 7,
        ..config::HouseholdConfig::default()
    };
    assert_eq!(
        notification_interruption_level("Laundry finished", &delivery, &household, 23),
        "passive"
    );
    assert_eq!(
        notification_interruption_level("Smoke detected in the kitchen", &delivery, &household, 23,),
        "critical"
    );
    assert_eq!(
        notification_interruption_level(
            "Front door has been open for ten minutes",
            &delivery,
            &household,
            23,
        ),
        "time-sensitive"
    );
}

#[test]
fn notification_settings_report_secret_presence_without_returning_the_key() {
    let mut config = Config::default();
    config.notifications.brrr.enabled = true;
    config.notifications.brrr.webhook_key = "br_private_key_material".into();
    let settings = notification_delivery_snapshot(&config, true);
    assert!(settings.enabled);
    assert!(settings.webhook_configured);
    assert!(
        !serde_json::to_string(&settings)
            .expect("serialize settings")
            .contains("private_key_material")
    );
}

#[test]
fn webhook_secret_comparison_uses_full_digest() {
    assert!(constant_time_secret_eq(
        "sixteen-byte-secret",
        "sixteen-byte-secret"
    ));
    assert!(!constant_time_secret_eq(
        "sixteen-byte-secret",
        "sixteen-byte-secreu"
    ));
    assert!(!constant_time_secret_eq("short", "sixteen-byte-secret"));
}
