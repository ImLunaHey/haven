use crate::{
    AppState,
    domain::{ActivityEntry, RealtimeEvent},
};
use chrono::Utc;
use std::collections::VecDeque;
use uuid::Uuid;

pub(crate) async fn record_activity(
    state: &AppState,
    kind: &str,
    title: String,
    reason: String,
    outcome: String,
) {
    let entry = ActivityEntry {
        id: Uuid::new_v4(),
        kind: kind.into(),
        title,
        reason,
        outcome,
        created_at: Utc::now(),
    };

    let mut activity = state.activity.write().await;
    push_bounded(&mut activity, entry.clone(), 200);
    drop(activity);

    let _ = state.tx.send(RealtimeEvent::ActivityCreated { entry });
}

fn push_bounded<T>(entries: &mut VecDeque<T>, entry: T, limit: usize) {
    if entries.len() >= limit {
        entries.pop_back();
    }
    entries.push_front(entry);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_activity_keeps_the_newest_entries() {
        let mut entries = VecDeque::from([2, 1]);

        push_bounded(&mut entries, 3, 2);

        assert_eq!(entries, VecDeque::from([3, 2]));
    }
}
