mod auth;
mod client;
mod tracker;
mod value;

pub use client::{SnmpPollResult, command, poll};

pub fn address(id: &str) -> String {
    format!("snmp:{id}")
}

pub fn tracker_address(device_id: &str, tracker_id: &str) -> String {
    format!("snmp-presence:{device_id}:{tracker_id}")
}
