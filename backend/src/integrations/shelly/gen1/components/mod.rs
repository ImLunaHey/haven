use crate::integrations::shelly::ComponentBatch;
use serde_json::Value;

mod helpers;
mod outputs;
mod sensors;

pub(super) fn map(
    configured_id: &str,
    device_name: &str,
    status: &Value,
    settings: &Value,
) -> Vec<ComponentBatch> {
    let mut batches = outputs::map(configured_id, device_name, status, settings);
    batches.extend(sensors::map(configured_id, device_name, status));
    batches
}
