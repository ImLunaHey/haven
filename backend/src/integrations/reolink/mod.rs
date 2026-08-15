mod client;
mod mapping;

pub use client::{Client, ReolinkError};
pub use mapping::{
    ChannelSnapshot, ChannelTarget, HostSnapshot, camera_address, command, observations,
};
