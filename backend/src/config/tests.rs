use super::*;

#[test]
fn partial_config_uses_defaults() {
    let config: Config =
        toml::from_str("[household]\naway_grace_seconds = 60").expect("valid test config");
    assert_eq!(config.household.away_grace_seconds, 60);
    assert_eq!(config.household.network_presence_grace_seconds, 300);
    assert_eq!(config.server.bind, "0.0.0.0:8080");
    assert!(!config.notifications.brrr.enabled);
}

#[test]
fn saved_configuration_round_trips_integration_changes() {
    let path = std::env::temp_dir().join(format!("haven-config-{}.toml", uuid::Uuid::new_v4()));
    let mut config = Config::default();
    config.zigbee.enabled = true;
    config.zigbee.transport = "tcp://10.0.0.20:6638".into();
    config.bluetooth.enabled = true;
    config.bluetooth.active_scan = true;

    config.save_path(&path).expect("save test configuration");
    let loaded = Config::load_path(&path).expect("reload test configuration");
    std::fs::remove_file(&path).expect("remove test configuration");

    assert_eq!(loaded, config);
}

#[test]
fn enabled_zwave_requires_every_security_key() {
    let mut config = Config::default();
    config.zwave.enabled = true;
    assert!(config.validate(Path::new("test.toml")).is_err());
    config.zwave.s2_access_control_key = "00112233445566778899aabbccddeeff".into();
    config.zwave.s2_authenticated_key = "10112233445566778899aabbccddeeff".into();
    config.zwave.s2_unauthenticated_key = "20112233445566778899aabbccddeeff".into();
    config.zwave.s0_legacy_key = "30112233445566778899aabbccddeeff".into();
    config.zwave.s2_lr_access_control_key = "40112233445566778899aabbccddeeff".into();
    config.zwave.s2_lr_authenticated_key = "50112233445566778899aabbccddeeff".into();
    assert!(config.validate(Path::new("test.toml")).is_ok());
}

#[test]
fn household_members_are_validated_for_stable_network_identity() {
    let configured: Config = toml::from_str(
        r#"[household]
network_presence_grace_seconds = 600

[[household.members]]
id = "luna"
name = "Luna"
network_client_ids = ["client:phone"]"#,
    )
    .expect("valid household member config");
    assert_eq!(configured.household.members[0].name, "Luna");
    assert!(configured.validate(Path::new("test.toml")).is_ok());

    let duplicate: Config = toml::from_str(
        r#"[[household.members]]
id = "luna"
name = "Luna"
network_client_ids = ["client:phone"]

[[household.members]]
id = "guest"
name = "Guest"
network_client_ids = ["CLIENT:PHONE"]"#,
    )
    .expect("valid TOML shape");
    assert!(duplicate.validate(Path::new("test.toml")).is_err());
}

#[test]
fn solar_coordinates_must_be_complete_and_bounded() {
    let incomplete: Config =
        toml::from_str("[household]\nlatitude = 51.5").expect("valid TOML shape");
    assert!(incomplete.validate(Path::new("test.toml")).is_err());
    let complete: Config = toml::from_str("[household]\nlatitude = 51.5074\nlongitude = -0.1278")
        .expect("valid coordinates");
    assert!(complete.validate(Path::new("test.toml")).is_ok());
}

#[test]
fn local_observability_integrations_are_validated() {
    let valid: Config = toml::from_str(
        r#"[weather]
enabled = true

[ping]
enabled = true
poll_seconds = 30
timeout_seconds = 2

[[ping.targets]]
address = "10.0.0.1"
name = "Gateway"

[system_monitor]
enabled = true
name = "Haven host"
disk_path = "/"

[wake_on_lan]
enabled = true

[[wake_on_lan.targets]]
mac = "00:11:22:AA:BB:CC"
name = "Storage server"
host = "10.0.0.20""#,
    )
    .expect("valid integration config");
    assert!(valid.validate(Path::new("test.toml")).is_ok());

    let duplicate: Config = toml::from_str(
        r#"[[ping.targets]]
address = "gateway.local"
name = "Gateway"

[[ping.targets]]
address = "GATEWAY.LOCAL"
name = "Duplicate""#,
    )
    .expect("valid TOML shape");
    assert!(duplicate.validate(Path::new("test.toml")).is_err());

    let invalid_wake: Config = toml::from_str(
        r#"[[wake_on_lan.targets]]
mac = "invalid"
name = "Storage server""#,
    )
    .expect("valid TOML shape");
    assert!(invalid_wake.validate(Path::new("test.toml")).is_err());
}

#[test]
fn rest_resources_require_typed_pointers_and_safe_commands() {
    let valid: Config = toml::from_str(
        r#"[rest]
enabled = true

[[rest.resources]]
id = "air-monitor"
name = "Air monitor"
url = "http://10.0.0.40/state"

[[rest.resources.capabilities]]
kind = "temperature"
json_pointer = "/climate/temperature"
value_type = "number"
unit = "°C"

[rest.resources.capabilities.command]
url = "http://10.0.0.40/target"
method = "PUT"
value_field = "value""#,
    )
    .expect("valid REST config");
    assert!(valid.validate(Path::new("test.toml")).is_ok());

    let unsafe_method: Config = toml::from_str(
        r#"[[rest.resources]]
id = "air-monitor"
name = "Air monitor"
url = "http://10.0.0.40/state"

[[rest.resources.capabilities]]
kind = "temperature"
json_pointer = "not-a-pointer"
value_type = "number"

[rest.resources.capabilities.command]
url = "http://10.0.0.40/target"
method = "DELETE""#,
    )
    .expect("valid TOML shape");
    assert!(unsafe_method.validate(Path::new("test.toml")).is_err());
}

#[test]
fn nut_devices_require_safe_protocol_tokens_and_auth_pairs() {
    let valid: Config = toml::from_str(
        r#"[nut]
enabled = true

[[nut.devices]]
id = "rack-ups"
name = "Rack UPS"
host = "10.0.0.50"
ups = "main"
username = "haven"
password = "secret""#,
    )
    .expect("valid NUT config");
    assert!(valid.validate(Path::new("test.toml")).is_ok());

    let injected: Config = toml::from_str(
        r#"[[nut.devices]]
id = "rack-ups"
name = "Rack UPS"
host = "10.0.0.50"
ups = "main\nLIST UPS""#,
    )
    .expect("valid TOML shape");
    assert!(injected.validate(Path::new("test.toml")).is_err());
}

#[test]
fn moon_polling_is_bounded_for_hot_reload() {
    let mut config = Config::default();
    config.moon.enabled = true;
    config.moon.poll_seconds = 60;
    assert!(config.validate(Path::new("test.toml")).is_ok());
    config.moon.poll_seconds = 1;
    assert!(config.validate(Path::new("test.toml")).is_err());
}

#[test]
fn bluetooth_keys_are_hot_reloadable_config_values() {
    let config: Config = toml::from_str(
            "[bluetooth]\nenabled = true\n[bluetooth.keys]\n\"A5:80:8F:E6:48:54\" = \"231d39c1d7cc1ab1aee224cd096db932\"",
        )
        .expect("valid encrypted sensor config");
    assert_eq!(config.bluetooth.keys.len(), 1);
    assert!(config.validate(Path::new("test.toml")).is_ok());
    let mut invalid = config;
    invalid
        .bluetooth
        .keys
        .insert("sensor".into(), "not-a-key".into());
    assert!(invalid.validate(Path::new("test.toml")).is_err());
}

#[test]
fn brrr_requires_a_webhook_key_when_enabled() {
    let configured: Config = toml::from_str(
        "[notifications.brrr]\nenabled = true\nwebhook_key = 'br_usr_1234567890123456'",
    )
    .expect("valid notification config");
    assert_eq!(configured.notifications.brrr.title, "Haven");
    assert!(configured.validate(Path::new("test.toml")).is_ok());

    let missing: Config =
        toml::from_str("[notifications.brrr]\nenabled = true").expect("valid TOML shape");
    assert!(missing.validate(Path::new("test.toml")).is_err());
}

#[test]
fn notification_provider_routes_are_hot_reloadable_and_validated() {
    let configured: Config = toml::from_str(
        r#"[[notifications.providers]]
id = "family"
enabled = true
kind = "ntfy"
base_url = "https://ntfy.example.test"
topic = "haven"

[[notifications.providers]]
id = "chat"
enabled = true
kind = "discord"
base_url = "https://discord.example.test/webhook""#,
    )
    .expect("valid provider config");
    assert_eq!(configured.notifications.providers.len(), 2);
    assert!(configured.validate(Path::new("test.toml")).is_ok());

    let duplicate: Config = toml::from_str(
        r#"[[notifications.providers]]
id = "chat"
kind = "discord"

[[notifications.providers]]
id = "CHAT"
kind = "slack""#,
    )
    .expect("valid TOML shape");
    assert!(duplicate.validate(Path::new("test.toml")).is_err());

    let incomplete: Config = toml::from_str(
        r#"[[notifications.providers]]
id = "sms"
enabled = true
kind = "twilio_sms"
token = "account-sid""#,
    )
    .expect("valid TOML shape");
    assert!(incomplete.validate(Path::new("test.toml")).is_err());
}

#[test]
fn native_service_targets_are_hot_reloadable_and_validated() {
    let configured: Config = toml::from_str(
        r#"[services]
enabled = true
poll_seconds = 30

[[services.targets]]
id = "sonarr"
name = "Sonarr"
kind = "sonarr"
base_url = "http://10.0.0.20:8989"
token = "api-key"

[[services.targets]]
id = "nextcloud"
name = "Nextcloud"
kind = "nextcloud"
base_url = "https://cloud.example.test""#,
    )
    .expect("valid service config");
    assert_eq!(configured.services.targets.len(), 2);
    assert!(configured.validate(Path::new("test.toml")).is_ok());

    let missing_token: Config = toml::from_str(
        r#"[services]
enabled = true

[[services.targets]]
id = "sonarr"
name = "Sonarr"
kind = "sonarr"
base_url = "http://10.0.0.20:8989""#,
    )
    .expect("valid TOML shape");
    assert!(missing_token.validate(Path::new("test.toml")).is_err());

    let recipe: Config = toml::from_str(
        r#"[services]
enabled = true

[[services.recipe_targets]]
id = "transmission"
name = "Transmission"
domain = "transmission"
base_url = "http://10.0.0.20:9091"
username = "haven"
password = "secret""#,
    )
    .expect("valid recipe service config");
    assert!(recipe.validate(Path::new("test.toml")).is_ok());

    let webhook: Config = toml::from_str(
        r#"[services]
enabled = true

[[services.recipe_targets]]
id = "abode"
name = "Abode"
domain = "abode"
webhook_secret = "sixteen-byte-secret""#,
    )
    .expect("valid webhook recipe config");
    assert!(webhook.validate(Path::new("test.toml")).is_ok());

    let missing_webhook_secret: Config = toml::from_str(
        r#"[services]
enabled = true

[[services.recipe_targets]]
id = "abode"
name = "Abode"
domain = "abode""#,
    )
    .expect("valid TOML shape");
    assert!(
        missing_webhook_secret
            .validate(Path::new("test.toml"))
            .is_err()
    );
}

#[test]
fn matter_requires_explicit_attestation_trust() {
    let production: Config =
        toml::from_str("[matter]\nenabled = true\npaa_roots = 'certs/paa'\ncd_roots = 'certs/cd'")
            .expect("valid Matter config");
    assert!(production.validate(Path::new("test.toml")).is_ok());

    let unsafe_default: Config =
        toml::from_str("[matter]\nenabled = true").expect("valid TOML shape");
    assert!(unsafe_default.validate(Path::new("test.toml")).is_err());

    let development: Config = toml::from_str(
        "[matter]\nenabled = true\nallow_test_roots = true\nthread_dataset_hex = '0a0b'",
    )
    .expect("valid development config");
    assert!(development.validate(Path::new("test.toml")).is_ok());
}

#[test]
fn unifi_configuration_requires_credentials_when_enabled() {
    let missing: Config = toml::from_str("[unifi]\nenabled = true").expect("valid config shape");
    assert!(missing.validate(Path::new("test.toml")).is_err());
    let configured: Config = toml::from_str(
            "[unifi]\nenabled = true\nbase_url = 'https://unifi.local'\napi_key = 'secret'\npoll_seconds = 15",
        )
        .expect("valid config");
    assert!(configured.validate(Path::new("test.toml")).is_ok());
}

#[test]
fn enabled_auth_requires_a_valid_owner() {
    let without_owner: Config = toml::from_str(
        r#"[auth]
enabled = true
session_hours = 24"#,
    )
    .expect("valid syntax");
    assert!(without_owner.validate(Path::new("test.toml")).is_err());

    let with_owner: Config = toml::from_str(
            r#"[auth]
enabled = true
session_hours = 24

[[auth.users]]
username = "luna"
name = "Luna"
password_hash = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHRzYWx0c2FsdA$Z1yP8xlQ120iJzIN2A7V6bu9a3E8NeJHx0VjUdHYN8M"
role = "owner""#,
        )
        .expect("valid auth config");
    assert!(with_owner.validate(Path::new("test.toml")).is_ok());
}
