use super::{auth::authentication, tracker, value};
use crate::{
    config::{SnmpCapabilityConfig, SnmpDeviceConfig},
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use anyhow::{Context, Result, ensure};
use async_snmp::{ClientBuilder, Oid, Retry};
use std::time::Duration;

#[derive(Debug)]
pub struct SnmpPollResult {
    pub observations: Vec<ObservedCapability>,
    pub presence: Vec<tracker::SnmpPresenceObservation>,
}

pub async fn poll(device: &SnmpDeviceConfig, timeout_seconds: u64) -> Result<SnmpPollResult> {
    let oids = device
        .capabilities
        .iter()
        .map(|capability| parse_oid(&capability.oid))
        .collect::<Result<Vec<_>>>()?;
    let client = client(device, timeout_seconds).await?;
    let varbinds = if oids.is_empty() {
        Vec::new()
    } else {
        client
            .get_many(&oids)
            .await
            .with_context(|| format!("SNMP GET failed for {}", device.id))?
    };
    ensure!(
        varbinds.len() == device.capabilities.len(),
        "SNMP response did not contain every requested value"
    );
    let observations = device
        .capabilities
        .iter()
        .zip(varbinds)
        .map(|(capability, varbind)| {
            Ok(ObservedCapability {
                name: Some(capability.name.clone()),
                kind: capability.kind.clone(),
                value: value::decode(&varbind.value, capability)
                    .with_context(|| format!("could not decode SNMP OID {}", capability.oid))?,
                unit: capability.unit.clone(),
                writable: capability.command.is_some(),
                options: capability.options.clone(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let presence = futures::future::try_join_all(
        device
            .trackers
            .iter()
            .map(|target| tracker::poll(&client, target)),
    )
    .await?;
    Ok(SnmpPollResult {
        observations,
        presence,
    })
}

pub async fn command(
    device: &SnmpDeviceConfig,
    capability_name: &str,
    capability_kind: &CapabilityKind,
    desired: &CapabilityValue,
    timeout_seconds: u64,
) -> Result<()> {
    let capability = find_capability(device, capability_name, capability_kind)?;
    let command = capability
        .command
        .as_ref()
        .context("SNMP capability is read-only")?;
    let oid = parse_oid(command.oid.as_deref().unwrap_or(&capability.oid))?;
    let encoded = value::encode(desired, capability)?;
    client(device, timeout_seconds)
        .await?
        .set(&oid, encoded)
        .await
        .with_context(|| format!("SNMP SET failed for {}", device.id))?;
    Ok(())
}

fn find_capability<'a>(
    device: &'a SnmpDeviceConfig,
    name: &str,
    kind: &CapabilityKind,
) -> Result<&'a SnmpCapabilityConfig> {
    device
        .capabilities
        .iter()
        .find(|candidate| candidate.name == name && candidate.kind == *kind)
        .context("SNMP capability is not configured")
}

async fn client(device: &SnmpDeviceConfig, timeout_seconds: u64) -> Result<async_snmp::Client> {
    ClientBuilder::new((device.host.clone(), device.port), authentication(device))
        .timeout(Duration::from_secs(timeout_seconds))
        .retry(Retry::none())
        .max_oids_per_request(128)
        .max_walk_results(4_096)
        .connect()
        .await
        .with_context(|| format!("could not connect to SNMP device {}", device.id))
}

fn parse_oid(value: &str) -> Result<Oid> {
    let oid = Oid::parse(value).context("invalid configured SNMP OID")?;
    oid.validate().context("invalid configured SNMP OID arcs")?;
    Ok(oid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        SnmpCommandConfig, SnmpTrackerConfig, SnmpValueType, SnmpVersion, SnmpWriteType,
    };
    use async_snmp::{
        Value,
        agent::Agent,
        handler::{
            BoxFuture, GetNextResult, GetResult, HandlerResult, MibHandler, RequestContext,
            SetResult,
        },
        oid,
        varbind::VarBind,
    };
    use std::sync::{Arc, RwLock};

    const SWITCH_OID: [u32; 9] = [1, 3, 6, 1, 4, 1, 55555, 1, 0];
    const TRACKER_OID: [u32; 9] = [1, 3, 6, 1, 4, 1, 55555, 2, 1];
    const TRACKER_MAC: [u8; 6] = [0x00, 0x11, 0x22, 0xaa, 0xbb, 0xcc];

    struct SwitchHandler(RwLock<i32>);

    impl MibHandler for SwitchHandler {
        fn get<'a>(
            &'a self,
            _: &'a RequestContext,
            oid: &'a Oid,
        ) -> BoxFuture<'a, HandlerResult<GetResult>> {
            Box::pin(async move {
                Ok(if oid.as_ref() == SWITCH_OID {
                    GetResult::Value(Value::Integer(*self.0.read().expect("read switch")))
                } else if oid.as_ref() == TRACKER_OID {
                    GetResult::Value(Value::OctetString(TRACKER_MAC.to_vec().into()))
                } else {
                    GetResult::NoSuchObject
                })
            })
        }

        fn get_next<'a>(
            &'a self,
            _: &'a RequestContext,
            oid: &'a Oid,
        ) -> BoxFuture<'a, HandlerResult<GetNextResult>> {
            Box::pin(async move {
                let switch = Oid::from(SWITCH_OID.as_slice());
                let tracker = Oid::from(TRACKER_OID.as_slice());
                Ok(if oid < &switch {
                    GetNextResult::Value(VarBind::new(
                        switch,
                        Value::Integer(*self.0.read().expect("read switch")),
                    ))
                } else if oid < &tracker {
                    GetNextResult::Value(VarBind::new(
                        tracker,
                        Value::OctetString(TRACKER_MAC.to_vec().into()),
                    ))
                } else {
                    GetNextResult::EndOfMibView
                })
            })
        }

        fn test_set<'a>(
            &'a self,
            _: &'a RequestContext,
            oid: &'a Oid,
            value: &'a Value,
        ) -> BoxFuture<'a, SetResult> {
            Box::pin(async move {
                if oid.as_ref() == SWITCH_OID && matches!(value, Value::Integer(1 | 2)) {
                    SetResult::Ok
                } else {
                    SetResult::WrongValue
                }
            })
        }

        fn commit_set<'a>(
            &'a self,
            _: &'a RequestContext,
            oid: &'a Oid,
            value: &'a Value,
        ) -> BoxFuture<'a, SetResult> {
            Box::pin(async move {
                if oid.as_ref() == SWITCH_OID
                    && let Value::Integer(value) = value
                {
                    *self.0.write().expect("write switch") = *value;
                    SetResult::Ok
                } else {
                    SetResult::CommitFailed
                }
            })
        }
    }

    fn test_device(port: u16) -> SnmpDeviceConfig {
        SnmpDeviceConfig {
            id: "test-switch".into(),
            name: "Test switch".into(),
            host: "127.0.0.1".into(),
            port,
            version: SnmpVersion::V2c,
            community: "private".into(),
            capabilities: vec![SnmpCapabilityConfig {
                name: "Switch".into(),
                kind: CapabilityKind::Switch,
                oid: SWITCH_OID.map(|arc| arc.to_string()).join("."),
                value_type: SnmpValueType::Boolean,
                unit: None,
                scale: 1.0,
                offset: 0.0,
                true_value: Some("1".into()),
                false_value: Some("2".into()),
                options: vec![],
                command: Some(SnmpCommandConfig {
                    oid: None,
                    value_type: SnmpWriteType::Integer,
                    true_value: Some("1".into()),
                    false_value: Some("2".into()),
                }),
            }],
            trackers: vec![SnmpTrackerConfig {
                id: "phone".into(),
                name: "Phone".into(),
                base_oid: "1.3.6.1.4.1.55555.2".into(),
                mac: "00:11:22:aa:bb:cc".into(),
            }],
            ..SnmpDeviceConfig::default()
        }
    }

    #[tokio::test]
    async fn polls_and_controls_a_real_local_snmp_agent() {
        let agent = Arc::new(
            Agent::builder()
                .bind("127.0.0.1:0")
                .community(b"private")
                .handler(
                    oid!(1, 3, 6, 1, 4, 1, 55555),
                    Arc::new(SwitchHandler(RwLock::new(2))),
                )
                .build()
                .await
                .expect("build local agent"),
        );
        let port = agent.local_addr().port();
        let running_agent = agent.clone();
        let task = tokio::spawn(async move { running_agent.run().await });
        let device = test_device(port);

        let initial = poll(&device, 2).await.expect("poll local agent");
        assert_eq!(
            initial.observations[0].value,
            CapabilityValue::Boolean(false)
        );
        assert_eq!(initial.presence[0].name, "Phone");
        assert!(initial.presence[0].present);
        command(
            &device,
            "Switch",
            &CapabilityKind::Switch,
            &CapabilityValue::Boolean(true),
            2,
        )
        .await
        .expect("SET local agent");
        let updated = poll(&device, 2).await.expect("poll updated agent");
        assert_eq!(
            updated.observations[0].value,
            CapabilityValue::Boolean(true)
        );
        task.abort();
    }
}
