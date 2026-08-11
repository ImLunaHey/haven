use crate::{
    AppState, domain::RealtimeEvent, integration_ingest::ingest_observations_with_metadata,
    integrations,
};
use chrono::Utc;
use std::time::{Duration, Instant};

const POLL_INTERVAL: Duration = Duration::from_secs(60);

pub(crate) async fn sun_adapter(state: AppState) {
    let mut previous_coordinates = None;
    let mut last_poll = None;
    loop {
        let coordinates = {
            let config = state.config.load();
            (config.household.latitude, config.household.longitude)
        };
        let changed = previous_coordinates != Some(coordinates);
        previous_coordinates = Some(coordinates);
        match coordinates {
            (Some(latitude), Some(longitude))
                if changed
                    || last_poll.is_none_or(|last: Instant| last.elapsed() >= POLL_INTERVAL) =>
            {
                last_poll = Some(Instant::now());
                publish(&state, latitude, longitude).await;
            }
            (Some(_), Some(_)) => {}
            _ => disable(&state, changed).await,
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn publish(state: &AppState, latitude: f64, longitude: f64) {
    match integrations::sun::calculate(Utc::now(), latitude, longitude) {
        Ok(overview) => {
            ingest_observations_with_metadata(
                state,
                "sun:home",
                "Sun",
                "sun",
                None,
                Some("Haven".into()),
                Some("Local solar ephemeris".into()),
                integrations::sun::observations(&overview),
            )
            .await;
            let mut astronomy = state.astronomy.write().await;
            astronomy.sun_overview = Some(overview);
            astronomy.sun_status = "connected".into();
            drop(astronomy);
            let _ = state.tx.send(RealtimeEvent::SunChanged);
        }
        Err(error) => {
            state.astronomy.write().await.sun_status = "error".into();
            tracing::warn!(%error, "local solar ephemeris update failed");
        }
    }
}

async fn disable(state: &AppState, config_changed: bool) {
    let had_overview = {
        let mut astronomy = state.astronomy.write().await;
        astronomy.sun_status = "unconfigured".into();
        astronomy.sun_overview.take().is_some()
    };
    if config_changed {
        state
            .discoveries
            .write()
            .await
            .retain(|device| device.protocol != "sun");
        if had_overview {
            let _ = state.tx.send(RealtimeEvent::SunChanged);
        }
    }
}
