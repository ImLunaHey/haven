use super::*;

#[test]
fn maps_joined_clusters_to_typed_capabilities() {
    assert_eq!(
        seed_capability_for_cluster(0x0402).map(|capability| capability.kind),
        Some(crate::domain::CapabilityKind::Temperature)
    );
    assert_eq!(
        seed_capability_for_cluster(0x0006).map(|capability| capability.kind),
        Some(crate::domain::CapabilityKind::Switch)
    );
    assert_eq!(
        seed_capability_for_cluster(0x0300).map(|capability| capability.kind),
        Some(crate::domain::CapabilityKind::ColorTemperature)
    );
    assert!(seed_capability_for_cluster(0xFFFF).is_none());
}

#[test]
fn decodes_standard_zcl_reports_into_platform_values() {
    let temperature = decode_attribute_report(
        0x0402,
        0x0000,
        &core::types::Type::Int16(core::types::Int16::new(2_210)),
    )
    .expect("temperature report");
    assert_eq!(temperature.kind, CapabilityKind::Temperature);
    assert_eq!(temperature.value, CapabilityValue::Number(22.1));

    let humidity = decode_attribute_report(
        0x0405,
        0x0000,
        &core::types::Type::Uint16(core::types::Uint16::new(6_725)),
    )
    .expect("humidity report");
    assert_eq!(humidity.value, CapabilityValue::Number(67.25));

    let battery = decode_attribute_report(
        0x0001,
        0x0021,
        &core::types::Type::Uint8(core::types::Uint8::new(171)),
    )
    .expect("battery report");
    assert_eq!(battery.value, CapabilityValue::Number(85.5));

    let color_temperature = decode_attribute_report(
        0x0300,
        0x0007,
        &core::types::Type::Uint16(core::types::Uint16::new(370)),
    )
    .expect("color temperature report");
    assert_eq!(color_temperature.kind, CapabilityKind::ColorTemperature);
    assert_eq!(color_temperature.value, CapabilityValue::Number(370.0));
    assert_eq!(color_temperature.unit.as_deref(), Some("mired"));
    assert!(color_temperature.writable);
}

#[test]
fn validates_native_color_temperature_commands() {
    assert_eq!(
        color_temperature_mireds(&CapabilityValue::Number(250.0)).map(u16::from),
        Ok(250)
    );
    assert!(color_temperature_mireds(&CapabilityValue::Number(152.0)).is_err());
    assert!(color_temperature_mireds(&CapabilityValue::Boolean(true)).is_err());
}

#[test]
fn builds_standard_configure_reporting_payloads() {
    let temperature = reporting_specs(&BTreeSet::from([0x0402]), None)
        .into_iter()
        .next()
        .expect("temperature reporting spec");
    let frame = configure_reporting_frame(temperature);

    assert_eq!(frame.header().command_id(), CONFIGURE_REPORTING_COMMAND_ID);
    assert!(frame.header().control().disable_default_response());
    assert_eq!(
        frame.payload().as_ref(),
        &[0x00, 0x00, 0x00, 0x29, 30, 0, 88, 2, 10, 0]
    );
}

#[test]
fn only_configures_attributes_for_discovered_clusters() {
    let specs = reporting_specs(&BTreeSet::from([0x0006, 0x0B04, 0xFFFF]), None);

    assert_eq!(specs.len(), 4);
    assert_eq!(
        specs.iter().filter(|spec| spec.cluster == 0x0B04).count(),
        3
    );
    assert!(specs.iter().all(|spec| spec.cluster != 0xFFFF));
}

#[test]
fn selects_bounded_manufacturer_quirks() {
    assert_eq!(
        zigbee_quirk(Some("LUMI"), Some("lumi.weather")),
        Some(ZigbeeQuirk::Aqara)
    );
    assert_eq!(
        zigbee_quirk(Some("IKEA of Sweden"), Some("TRADFRI bulb E27")),
        Some(ZigbeeQuirk::Ikea)
    );
    assert_eq!(
        zigbee_quirk(Some("eWeLink"), Some("SNZB-02D")),
        Some(ZigbeeQuirk::Sonoff)
    );
    assert_eq!(zigbee_quirk(Some("Unknown"), Some("Sensor")), None);
}

#[test]
fn normalises_aqara_battery_voltage_to_percentage() {
    let battery = decode_attribute_report_with_quirk(
        0x0001,
        0x0020,
        &core::types::Type::Uint8(core::types::Uint8::new(29)),
        Some(ZigbeeQuirk::Aqara),
    )
    .expect("Aqara battery voltage");
    assert_eq!(battery.kind, CapabilityKind::Battery);
    assert_eq!(battery.value, CapabilityValue::Number(67.0));
    assert!(
        decode_attribute_report_with_quirk(
            0x0001,
            0x0020,
            &core::types::Type::Uint8(core::types::Uint8::new(29)),
            None,
        )
        .is_none()
    );
}

#[test]
fn applies_sonoff_reporting_thresholds_without_affecting_standard_devices() {
    let clusters = BTreeSet::from([0x0402, 0x0405]);
    let standard = reporting_specs(&clusters, None);
    let sonoff = reporting_specs(&clusters, Some(ZigbeeQuirk::Sonoff));
    assert_eq!(standard[0].minimum_interval, 30);
    assert_eq!(sonoff[0].minimum_interval, 10);
    assert_eq!(sonoff[0].reportable_change, &[5, 0]);
    assert_eq!(sonoff[1].reportable_change, &[50, 0]);
}

#[tokio::test]
async fn rejects_commissioning_without_a_ready_controller() {
    let (realtime, _) = broadcast::channel(4);
    let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
    assert!(matches!(
        service.start_commissioning(120).await,
        Err(StartCommissioningError::ControllerUnavailable)
    ));
}

#[tokio::test]
async fn integration_health_tracks_the_live_controller() {
    let (realtime, _) = broadcast::channel(4);
    let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
    assert_eq!(service.integration_status().await, "disabled");
    service.mark_ready().await;
    assert_eq!(service.integration_status().await, "connected");
    service.mark_error("radio disconnected").await;
    assert_eq!(service.integration_status().await, "error");
    assert_eq!(
        service.diagnostics().await.last_error.as_deref(),
        Some("radio disconnected")
    );
}

#[tokio::test]
async fn diagnostics_count_reports_commands_and_reconnects() {
    let (realtime, _) = broadcast::channel(4);
    let config = ZigbeeConfig {
        enabled: true,
        ..ZigbeeConfig::default()
    };
    let service = ZigbeeService::new(&config, realtime);
    service.configure(&config).await;
    service.mark_ready().await;
    service.record_report().await;
    service.record_command(&Ok(())).await;
    service.record_command(&Err("offline".into())).await;

    let diagnostics = service.diagnostics().await;
    assert_eq!(diagnostics.controller_state, ZigbeeControllerState::Ready);
    assert_eq!(diagnostics.reconnect_attempts, 1);
    assert_eq!(diagnostics.reports_received, 1);
    assert_eq!(diagnostics.commands_succeeded, 1);
    assert_eq!(diagnostics.commands_failed, 1);
    assert!(diagnostics.connected_since.is_some());
    assert!(diagnostics.last_report_at.is_some());
}

#[tokio::test]
async fn network_formation_is_explicit_and_consumed_once() {
    let (realtime, _) = broadcast::channel(4);
    let backup_path =
        std::env::temp_dir().join(format!("haven-zigbee-network-{}.json", Uuid::new_v4()));
    let service = ZigbeeService::new(
        &ZigbeeConfig {
            enabled: true,
            network_backup: backup_path.to_string_lossy().into_owned(),
            ..ZigbeeConfig::default()
        },
        realtime,
    );
    service.mark_error("no network").await;
    assert!(matches!(
        service.create_network("yes").await,
        Err(CreateNetworkError::ConfirmationRequired)
    ));
    assert!(service.take_network_startup().await.is_none());

    let status = service
        .create_network(FORM_NETWORK_CONFIRMATION)
        .await
        .expect("explicit formation request");
    assert_eq!(status.state, ZigbeeControllerState::Connecting);
    assert!(matches!(
        service.take_network_startup().await,
        Some(NetworkStartup::Create(_))
    ));
    assert!(service.take_network_startup().await.is_none());
    assert!(service.backup_status().await.available);
    std::fs::remove_file(backup_path).expect("remove test backup");
}

#[test]
fn network_backups_reject_tampered_credentials() {
    let backup = new_network_backup(15);
    assert!(validate_network_backup(&backup).is_ok());
    assert!(network_credentials(&backup).is_ok());

    let mut tampered = backup;
    let replacement = if tampered.network_key.starts_with("00") {
        "ff"
    } else {
        "00"
    };
    tampered.network_key.replace_range(..2, replacement);
    assert_eq!(
        validate_network_backup(&tampered),
        Err("checksum does not match the network credentials".into())
    );
}

#[tokio::test]
async fn validates_zigbee_ota_headers_before_offering_images() {
    let image_path = std::env::temp_dir().join(format!("haven-ota-{}.ota", Uuid::new_v4()));
    let mut bytes = Vec::with_capacity(56);
    bytes.extend_from_slice(&0x0bee_f11e_u32.to_le_bytes());
    bytes.extend_from_slice(&0x0100_u16.to_le_bytes());
    bytes.extend_from_slice(&56_u16.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&0x1234_u16.to_le_bytes());
    bytes.extend_from_slice(&0x0001_u16.to_le_bytes());
    bytes.extend_from_slice(&0x0102_0304_u32.to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    let mut description = [0_u8; 32];
    description[..10].copy_from_slice(b"Haven test");
    bytes.extend_from_slice(&description);
    bytes.extend_from_slice(&56_u32.to_le_bytes());
    assert_eq!(bytes.len(), 56);

    persist_ota_image(image_path.clone(), bytes)
        .await
        .expect("write test OTA image");
    let (image, status) = parse_ota_image(image_path.clone())
        .await
        .expect("parse valid OTA image");
    assert_eq!(status.state, ZigbeeOtaState::Offered);
    assert_eq!(status.description.as_deref(), Some("Haven test"));
    assert_eq!(status.manufacturer_code, Some(0x1234));
    assert_eq!(status.file_version, Some(0x0102_0304));
    drop(image);
    std::fs::remove_file(image_path).expect("remove test OTA image");
}

#[test]
fn rejects_oversized_and_truncated_ota_uploads() {
    assert!(validate_ota_size(55).is_err());
    assert!(validate_ota_size(MAX_OTA_IMAGE_BYTES + 1).is_err());
    assert!(validate_ota_size(56).is_ok());
}

#[tokio::test]
async fn restore_requires_confirmation_before_reinitializing_radio() {
    let (realtime, _) = broadcast::channel(4);
    let backup_path =
        std::env::temp_dir().join(format!("haven-zigbee-restore-{}.json", Uuid::new_v4()));
    let service = ZigbeeService::new(
        &ZigbeeConfig {
            enabled: true,
            network_backup: backup_path.to_string_lossy().into_owned(),
            ..ZigbeeConfig::default()
        },
        realtime,
    );
    service.mark_error("radio requires restore").await;
    let backup = new_network_backup(20);

    assert!(matches!(
        service
            .restore_network(RestoreZigbeeNetworkInput {
                confirmation: "restore".into(),
                backup: backup.clone(),
            })
            .await,
        Err(RestoreNetworkError::ConfirmationRequired)
    ));
    service
        .restore_network(RestoreZigbeeNetworkInput {
            confirmation: RESTORE_NETWORK_CONFIRMATION.into(),
            backup,
        })
        .await
        .expect("confirmed restore");
    assert!(matches!(
        service.take_network_startup().await,
        Some(NetworkStartup::Restore(_))
    ));
    std::fs::remove_file(backup_path).expect("remove test backup");
}

#[tokio::test]
async fn healthy_or_disabled_radios_cannot_be_reformed() {
    let (realtime, _) = broadcast::channel(4);
    let disabled = ZigbeeService::new(&ZigbeeConfig::default(), realtime.clone());
    assert!(matches!(
        disabled.create_network(FORM_NETWORK_CONFIRMATION).await,
        Err(CreateNetworkError::Disabled)
    ));

    let healthy = ZigbeeService::new(
        &ZigbeeConfig {
            enabled: true,
            ..ZigbeeConfig::default()
        },
        realtime,
    );
    healthy.mark_ready().await;
    assert!(matches!(
        healthy.create_network(FORM_NETWORK_CONFIRMATION).await,
        Err(CreateNetworkError::ControllerNotFailed)
    ));
}

#[tokio::test]
async fn validates_commissioning_window_before_contacting_radio() {
    let (realtime, _) = broadcast::channel(4);
    let service = ZigbeeService::new(&ZigbeeConfig::default(), realtime);
    assert!(matches!(
        service.start_commissioning(255).await,
        Err(StartCommissioningError::InvalidDuration)
    ));
}

#[tokio::test]
async fn commissioning_uses_the_coordinator_command_boundary() {
    let (realtime, _) = broadcast::channel(4);
    let service = ZigbeeService::new(
        &ZigbeeConfig {
            enabled: true,
            ..ZigbeeConfig::default()
        },
        realtime,
    );
    let (commands, mut receiver) = mpsc::channel(1);
    service.set_commands(Some(commands)).await;
    tokio::spawn(async move {
        let Some(Command::PermitJoin { seconds, response }) = receiver.recv().await else {
            return;
        };
        assert_eq!(seconds, 120);
        let _ = response.send(Ok(Utc::now() + chrono::Duration::seconds(120)));
    });

    let status = service
        .start_commissioning(120)
        .await
        .expect("pairing opens");
    assert_eq!(status.state, ZigbeeControllerState::Commissioning);
    assert!(status.session_id.is_some());
    assert!(status.permit_join_until.is_some());
}

#[tokio::test]
async fn capability_commands_use_the_coordinator_boundary() {
    let (realtime, _) = broadcast::channel(4);
    let service = ZigbeeService::new(
        &ZigbeeConfig {
            enabled: true,
            ..ZigbeeConfig::default()
        },
        realtime,
    );
    let (commands, mut receiver) = mpsc::channel(1);
    service.set_commands(Some(commands)).await;
    tokio::spawn(async move {
        let Some(Command::SetCapability {
            address,
            kind,
            value,
            response,
        }) = receiver.recv().await
        else {
            return;
        };
        assert_eq!(address, "zigbee:00:11:22:33:44:55:66:77");
        assert_eq!(kind, CapabilityKind::Switch);
        assert_eq!(value, CapabilityValue::Boolean(true));
        let _ = response.send(Ok(()));
    });

    service
        .command(
            "zigbee:00:11:22:33:44:55:66:77".into(),
            CapabilityKind::Switch,
            CapabilityValue::Boolean(true),
        )
        .await
        .expect("command reaches coordinator boundary");
}
