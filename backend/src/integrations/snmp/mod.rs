mod auth;
mod client;
mod value;

pub use client::{command, poll};

pub fn address(id: &str) -> String {
    format!("snmp:{id}")
}
