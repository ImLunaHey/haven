use std::{sync::Arc, time::Duration};

use tokio::{sync::Mutex, time::Instant};

const REQUEST_INTERVAL: Duration = Duration::from_secs(3);

#[derive(Clone)]
pub(super) struct RequestPacer {
    next_request_at: Arc<Mutex<Instant>>,
    interval: Duration,
}

impl Default for RequestPacer {
    fn default() -> Self {
        Self::new(REQUEST_INTERVAL)
    }
}

impl RequestPacer {
    fn new(interval: Duration) -> Self {
        Self {
            next_request_at: Arc::new(Mutex::new(Instant::now())),
            interval,
        }
    }

    pub(super) async fn wait(&self) {
        let mut next_request_at = self.next_request_at.lock().await;
        tokio::time::sleep_until(*next_request_at).await;
        *next_request_at = Instant::now() + self.interval;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn concurrent_callers_are_serialized_at_the_configured_interval() {
        let interval = Duration::from_millis(20);
        let pacer = RequestPacer::new(interval);
        let started_at = Instant::now();
        let first = {
            let pacer = pacer.clone();
            tokio::spawn(async move {
                pacer.wait().await;
                Instant::now()
            })
        };
        let second = tokio::spawn(async move {
            pacer.wait().await;
            Instant::now()
        });
        let first_at = first.await.unwrap();
        let second_at = second.await.unwrap();
        let separation = first_at.max(second_at) - first_at.min(second_at);
        assert!(first_at >= started_at);
        assert!(separation >= interval.saturating_sub(Duration::from_millis(2)));
    }
}
