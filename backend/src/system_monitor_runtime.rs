use crate::{
    AppState, integration_ingest::ingest_home_observations_with_metadata,
    integrations::system_monitor::SystemMonitor,
};
use std::{path::Path, time::Instant};
use tokio::time::Duration;

pub(crate) async fn system_monitor_adapter(state: AppState) {
    let mut monitor = SystemMonitor::new();
    let mut previous = None;
    let mut last_poll: Option<Instant> = None;
    loop {
        let config = state.config.load().system_monitor.clone();
        let changed = previous.as_ref() != Some(&config);
        previous = Some(config.clone());
        if !config.enabled {
            *state.system_monitor_status.write().await = "disabled".into();
        } else if changed
            || last_poll.is_none_or(|last| {
                last.elapsed()
                    >= crate::integrations::system_monitor::polling_delay(config.poll_seconds)
            })
        {
            last_poll = Some(Instant::now());
            let observations = monitor.sample(Path::new(&config.disk_path)).await;
            ingest_home_observations_with_metadata(
                &state,
                "system-monitor:local",
                &config.name,
                "system_monitor",
                None,
                Some("Haven".into()),
                Some(std::env::consts::OS.into()),
                observations,
            )
            .await;
            *state.system_monitor_status.write().await = "connected".into();
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}
