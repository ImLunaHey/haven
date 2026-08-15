mod client;
mod mapping;

pub use client::{Client, SwitchBotError};
pub use mapping::{DeviceSnapshot, command, device_address, observations, supported_device};
