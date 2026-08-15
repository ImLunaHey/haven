use crate::*;

use super::CapabilityCommandTarget;

mod adapter;
mod apple_tv;
mod esphome;
mod google_cast;
mod hue;
mod lifx;
mod local_network;
mod mqtt;
mod native;
mod netatmo;
mod nut;
mod onvif;
mod recipe;
mod roku;
mod samsung_tv;
mod shelly;
mod snmp;
mod sonos;
mod tasmota;
mod upnp;
mod wiz;
mod wled;

pub(super) async fn dispatch(
    state: &AppState,
    target: &CapabilityCommandTarget,
    value: &CapabilityValue,
) -> Result<bool, StatusCode> {
    if native::dispatch(state, target, value).await?
        || apple_tv::dispatch(state, target, value).await?
        || esphome::dispatch(state, target, value).await?
        || google_cast::dispatch(state, target, value).await?
        || hue::dispatch(state, target, value).await?
        || lifx::dispatch(state, target, value).await?
        || netatmo::dispatch(state, target, value).await?
        || local_network::dispatch(state, target, value).await?
        || nut::dispatch(state, target, value).await?
        || onvif::dispatch(state, target, value).await?
        || shelly::dispatch(state, target, value).await?
        || snmp::dispatch(state, target, value).await?
        || sonos::dispatch(state, target, value).await?
        || tasmota::dispatch(state, target, value).await?
        || upnp::dispatch(state, target, value).await?
        || wled::dispatch(state, target, value).await?
        || wiz::dispatch(state, target, value).await?
        || recipe::dispatch(state, target, value).await?
        || roku::dispatch(state, target, value).await?
        || samsung_tv::dispatch(state, target, value).await?
        || mqtt::dispatch(state, target, value).await?
    {
        return Ok(true);
    }
    adapter::dispatch(state, target, value).await
}
