use std::collections::HashMap;

use serde_json::Value;

use super::BoschShcError;

#[derive(Debug, Clone)]
pub struct ServiceSnapshot {
    pub id: String,
    pub state: Value,
}

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub controller_config_id: String,
    pub controller_identity: String,
    pub id: String,
    pub name: String,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub available: bool,
    pub services: HashMap<String, ServiceSnapshot>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventOutcome {
    Updated,
    RefreshRequired,
    Ignored,
}

impl DeviceSnapshot {
    pub(crate) fn from_value(
        controller_config_id: &str,
        controller_identity: &str,
        value: &Value,
    ) -> Result<Self, BoschShcError> {
        let id = string(value, "id")
            .ok_or_else(|| BoschShcError::InvalidResponse("device is missing id".into()))?;
        Ok(Self {
            controller_config_id: controller_config_id.into(),
            controller_identity: controller_identity.into(),
            name: string(value, "name").unwrap_or_else(|| format!("Bosch device {id}")),
            model: string(value, "deviceModel"),
            serial: string(value, "serial"),
            available: !matches!(string(value, "status").as_deref(), Some("UNAVAILABLE")),
            id,
            services: HashMap::new(),
        })
    }

    pub fn identity(&self) -> String {
        format!("{}:{}", self.controller_identity, self.id)
    }

    pub(crate) fn merge_event(&mut self, event: &Value) -> EventOutcome {
        let event_type = string(event, "@type").unwrap_or_default();
        if event_type == "DeviceServiceData"
            && string(event, "deviceId").as_deref() == Some(&self.id)
            && let Some(service_id) = string(event, "id")
            && let Some(state) = event.get("state")
        {
            let entry = self
                .services
                .entry(service_id.clone())
                .or_insert(ServiceSnapshot {
                    id: service_id,
                    state: Value::Object(Default::default()),
                });
            merge_object(&mut entry.state, state);
            self.available = true;
            return EventOutcome::Updated;
        }
        if matches!(
            event_type.as_str(),
            "DeviceData" | "DeviceAdded" | "DeviceDeleted"
        ) {
            return EventOutcome::RefreshRequired;
        }
        EventOutcome::Ignored
    }
}

pub(crate) fn merge_object(target: &mut Value, patch: &Value) {
    let (Some(target), Some(patch)) = (target.as_object_mut(), patch.as_object()) else {
        *target = patch.clone();
        return;
    };
    for (key, value) in patch {
        target.insert(key.clone(), value.clone());
    }
}

fn string(value: &Value, key: &str) -> Option<String> {
    value.get(key)?.as_str().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn partial_service_events_merge_without_losing_fields() {
        let mut device = DeviceSnapshot::from_value(
            "home",
            "controller",
            &json!({"id":"thermostat","name":"Study"}),
        )
        .unwrap();
        device.services.insert(
            "RoomClimateControl".into(),
            ServiceSnapshot {
                id: "RoomClimateControl".into(),
                state: json!({"@type":"roomClimateControlState","setpointTemperature":20.0}),
            },
        );
        assert_eq!(
            device.merge_event(&json!({
                "@type":"DeviceServiceData", "deviceId":"thermostat",
                "id":"RoomClimateControl", "state":{"setpointTemperature":21.0}
            })),
            EventOutcome::Updated
        );
        let state = &device.services["RoomClimateControl"].state;
        assert_eq!(state["@type"], "roomClimateControlState");
        assert_eq!(state["setpointTemperature"], 21.0);
    }
}
