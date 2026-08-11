use crate::{AppState, thread::ThreadNetworkStatus};
use axum::{Json, extract::State};

pub(crate) async fn thread_status(State(state): State<AppState>) -> Json<ThreadNetworkStatus> {
    Json(state.thread.status().await)
}
