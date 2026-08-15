use reqwest::StatusCode;
use serde_json::{Map, Value};

use crate::config::NetatmoConfig;

use super::{
    client::{Client, Error, Inventory},
    mapping::{DeviceFamily, DeviceSnapshot},
};

const MAX_DEVICES: usize = 1_000;

impl Client {
    pub async fn inventory(&self, config: &NetatmoConfig) -> Result<Inventory, Error> {
        let topology = self.api(config, "api/homesdata", &[]).await?;
        let homes = topology
            .pointer("/body/homes")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::Invalid("homesdata did not contain homes".into()))?;
        let mut devices = Vec::new();
        let mut events = Vec::new();
        for home in homes.iter().take(100) {
            self.collect_home(config, home, &mut devices, &mut events)
                .await?;
        }
        for (endpoint, family) in [
            ("api/getstationsdata", DeviceFamily::Weather),
            ("api/gethomecoachsdata", DeviceFamily::Aircare),
        ] {
            match self.api(config, endpoint, &[]).await {
                Ok(value) => collect_account_devices(&value, family, &mut devices)?,
                Err(Error::Forbidden | Error::Http(StatusCode::NOT_FOUND)) => {}
                Err(error @ (Error::Authentication | Error::RateLimited)) => return Err(error),
                Err(error) => {
                    tracing::warn!(%error, endpoint, "optional Netatmo product inventory failed")
                }
            }
        }
        Ok(Inventory { devices, events })
    }

    async fn collect_home(
        &self,
        config: &NetatmoConfig,
        home: &Value,
        devices: &mut Vec<DeviceSnapshot>,
        events: &mut Vec<Value>,
    ) -> Result<(), Error> {
        let Some(home_id) = home.get("id").and_then(Value::as_str) else {
            return Ok(());
        };
        let status = match self
            .api(config, "api/homestatus", &[("home_id", home_id)])
            .await
        {
            Ok(value) => Some(value),
            Err(error @ (Error::Authentication | Error::RateLimited)) => return Err(error),
            Err(error) => {
                tracing::warn!(%error, home_id, "Netatmo home status failed; retaining topology data");
                None
            }
        };
        collect_home(
            home,
            status
                .as_ref()
                .and_then(|value| value.pointer("/body/home")),
            devices,
        )?;
        match self
            .api(config, "api/getevents", &[("home_id", home_id)])
            .await
        {
            Ok(value) => {
                if let Some(values) = value.pointer("/body/home/events").and_then(Value::as_array) {
                    events.extend(values.iter().take(500 - events.len()).cloned());
                }
            }
            Err(error @ (Error::Authentication | Error::RateLimited)) => return Err(error),
            Err(error) => {
                tracing::warn!(%error, home_id, "Netatmo event history failed; retaining earlier events")
            }
        }
        Ok(())
    }
}

fn collect_home(
    home: &Value,
    status: Option<&Value>,
    output: &mut Vec<DeviceSnapshot>,
) -> Result<(), Error> {
    let home_id = home.get("id").and_then(Value::as_str).unwrap_or_default();
    push_device(
        output,
        snapshot(home, status, DeviceFamily::Home, Some(home_id)),
    )?;
    for (key, family) in [
        ("rooms", DeviceFamily::Room),
        ("modules", DeviceFamily::Module),
    ] {
        collect_children(home, status, key, family, home_id, output)?;
    }
    Ok(())
}

fn collect_children(
    home: &Value,
    status: Option<&Value>,
    key: &str,
    family: DeviceFamily,
    home_id: &str,
    output: &mut Vec<DeviceSnapshot>,
) -> Result<(), Error> {
    let status_values = status
        .and_then(|value| value.get(key))
        .and_then(Value::as_array);
    for raw in home
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(id) = raw.get("id").and_then(Value::as_str) else {
            continue;
        };
        let status_raw = status_values.and_then(|values| {
            values
                .iter()
                .find(|value| value.get("id").and_then(Value::as_str) == Some(id))
        });
        push_device(output, snapshot(raw, status_raw, family, Some(home_id)))?;
    }
    Ok(())
}

fn collect_account_devices(
    value: &Value,
    family: DeviceFamily,
    output: &mut Vec<DeviceSnapshot>,
) -> Result<(), Error> {
    for raw in value
        .pointer("/body/devices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        push_device(output, snapshot(raw, None, family, None))?;
        for module in raw
            .get("modules")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            push_device(output, snapshot(module, None, family, None))?;
        }
    }
    Ok(())
}

fn snapshot(
    raw: &Value,
    status: Option<&Value>,
    family: DeviceFamily,
    home_id: Option<&str>,
) -> DeviceSnapshot {
    let mut merged = raw.clone();
    if let (Some(target), Some(source)) =
        (merged.as_object_mut(), status.and_then(Value::as_object))
    {
        merge(target, source);
    }
    DeviceSnapshot {
        id: text(&merged, &["id", "_id"]).unwrap_or_default().to_owned(),
        name: text(&merged, &["name", "module_name", "station_name"])
            .unwrap_or("Netatmo device")
            .to_owned(),
        model: merged
            .get("type")
            .and_then(Value::as_str)
            .map(str::to_owned),
        home_id: home_id.map(str::to_owned),
        family,
        raw: merged,
    }
}

fn text<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|key| value.get(*key).and_then(Value::as_str))
}

fn merge(target: &mut Map<String, Value>, source: &Map<String, Value>) {
    for (key, value) in source {
        target.insert(key.clone(), value.clone());
    }
}

fn push_device(output: &mut Vec<DeviceSnapshot>, device: DeviceSnapshot) -> Result<(), Error> {
    if device.id.is_empty() {
        return Ok(());
    }
    if output.len() >= MAX_DEVICES {
        return Err(Error::Invalid("device inventory too large".into()));
    }
    if let Some(existing) = output
        .iter_mut()
        .find(|candidate| candidate.id == device.id)
    {
        *existing = device;
    } else {
        output.push(device);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn home_status_overlays_topology_without_losing_identity() {
        let home = json!({
            "id": "home-1",
            "name": "Home",
            "rooms": [{"id":"room-1","name":"Kitchen"}],
            "modules": [{"id":"module-1","name":"Thermostat","type":"NATherm1"}]
        });
        let status = json!({
            "rooms": [{"id":"room-1","therm_measured_temperature":20.5}],
            "modules": [{"id":"module-1","reachable":true}]
        });
        let mut devices = Vec::new();

        collect_home(&home, Some(&status), &mut devices).expect("valid inventory");

        assert_eq!(devices.len(), 3);
        let room = devices
            .iter()
            .find(|device| device.id == "room-1")
            .expect("room");
        assert_eq!(room.home_id.as_deref(), Some("home-1"));
        assert_eq!(
            room.raw
                .get("therm_measured_temperature")
                .and_then(Value::as_f64),
            Some(20.5)
        );
        let module = devices
            .iter()
            .find(|device| device.id == "module-1")
            .expect("module");
        assert_eq!(module.model.as_deref(), Some("NATherm1"));
        assert_eq!(
            module.raw.get("reachable").and_then(Value::as_bool),
            Some(true)
        );
    }
}
