use chrono::{DateTime, Utc};
use reqwest::Url;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullPointSubscription {
    pub endpoint: Url,
    pub termination_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OnvifEvent {
    pub topic: String,
    pub timestamp: Option<DateTime<Utc>>,
    pub property_operation: Option<String>,
    pub source: HashMap<String, String>,
    pub data: HashMap<String, String>,
}

impl OnvifEvent {
    pub fn value(&self, name: &str) -> Option<&str> {
        self.data.get(name).map(String::as_str)
    }

    pub fn active(&self) -> Option<bool> {
        ["IsMotion", "LogicalState", "State", "Value"]
            .into_iter()
            .find_map(|name| self.value(name))
            .and_then(parse_boolean)
    }
}

fn parse_boolean(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "active" | "on" | "true" => Some(true),
        "0" | "inactive" | "off" | "false" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_common_onvif_boolean_event_values() {
        let mut event = OnvifEvent::default();
        event.data.insert("State".into(), "ACTIVE".into());
        assert_eq!(event.active(), Some(true));
        event.data.insert("State".into(), "0".into());
        assert_eq!(event.active(), Some(false));
    }
}
