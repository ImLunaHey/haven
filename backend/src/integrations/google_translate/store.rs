use bytes::Bytes;
use chrono::{DateTime, Duration, Utc};
use std::{collections::VecDeque, sync::Arc};
use tokio::sync::RwLock;
use uuid::Uuid;

const AUDIO_TTL_MINUTES: i64 = 60;

#[derive(Clone, Default)]
pub(crate) struct GoogleTtsStore {
    entries: Arc<RwLock<VecDeque<CachedAudio>>>,
}

struct CachedAudio {
    id: Uuid,
    expires_at: DateTime<Utc>,
    bytes: Bytes,
}

impl GoogleTtsStore {
    pub(crate) async fn insert(&self, bytes: Vec<u8>, limit: usize) -> (Uuid, DateTime<Utc>) {
        let id = Uuid::new_v4();
        let expires_at = Utc::now() + Duration::minutes(AUDIO_TTL_MINUTES);
        let mut entries = self.entries.write().await;
        prune(&mut entries);
        entries.push_front(CachedAudio {
            id,
            expires_at,
            bytes: Bytes::from(bytes),
        });
        entries.truncate(limit);
        (id, expires_at)
    }

    pub(crate) async fn get(&self, id: Uuid) -> Option<Bytes> {
        let mut entries = self.entries.write().await;
        prune(&mut entries);
        entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| entry.bytes.clone())
    }
}

fn prune(entries: &mut VecDeque<CachedAudio>) {
    let now = Utc::now();
    entries.retain(|entry| entry.expires_at > now);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cache_is_bounded_and_uses_opaque_ids() {
        let store = GoogleTtsStore::default();
        let (first, _) = store.insert(vec![1], 1).await;
        let (second, _) = store.insert(vec![2], 1).await;
        assert_ne!(first, second);
        assert!(store.get(first).await.is_none());
        assert_eq!(store.get(second).await.as_deref(), Some([2].as_slice()));
    }
}
