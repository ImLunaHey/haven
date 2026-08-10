use crate::{AppState, config::Config};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

pub(crate) async fn config_watcher(state: AppState, path: PathBuf) {
    let mut tick = tokio::time::interval(Duration::from_secs(2));
    loop {
        tick.tick().await;
        match Config::load_path(&path) {
            Ok(next) if *state.config.load_full() != next => apply_config(&state, &path, next),
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(%error, "configuration reload rejected; keeping last valid settings")
            }
        }
    }
}

fn apply_config(state: &AppState, path: &Path, next: Config) {
    let previous = state.config.load_full();
    if previous.server != next.server || previous.database != next.database {
        tracing::warn!("server.bind and database.url changes require a backend restart");
    }
    state.config.store(Arc::new(next));
    tracing::info!(path = %path.display(), "configuration hot-reloaded");
}
