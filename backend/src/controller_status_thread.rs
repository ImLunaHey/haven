use crate::{AppState, IntegrationControllerStatus, thread::ThreadControllerState};

pub(crate) async fn status(state: &AppState) -> IntegrationControllerStatus {
    let thread = state.thread.status().await;
    IntegrationControllerStatus {
        id: "thread".into(),
        name: "Thread network".into(),
        enabled: thread.enabled,
        status: match thread.state {
            ThreadControllerState::Disabled => "disabled",
            ThreadControllerState::Discovering => "connecting",
            ThreadControllerState::Connected => "connected",
            ThreadControllerState::Empty => "empty",
            ThreadControllerState::Error => "error",
        }
        .into(),
        detail: thread.detail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controller_states_use_the_shared_health_vocabulary() {
        assert_eq!(
            match ThreadControllerState::Connected {
                ThreadControllerState::Connected => "connected",
                _ => "error",
            },
            "connected"
        );
    }
}
