use std::time::Duration;

const MAX_RETRY_DELAY: Duration = Duration::from_secs(15 * 60);

#[derive(Default)]
pub(super) struct RetryBackoff {
    failures: u32,
}

impl RetryBackoff {
    pub(super) fn reset(&mut self) {
        self.failures = 0;
    }

    pub(super) fn failure(&mut self, base: Duration, retry_after: Option<Duration>) -> Duration {
        let multiplier = 1_u32 << self.failures.min(4);
        self.failures = self.failures.saturating_add(1);
        base.saturating_mul(multiplier)
            .min(MAX_RETRY_DELAY)
            .max(retry_after.unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failures_back_off_exponentially_and_reset_after_success() {
        let mut backoff = RetryBackoff::default();
        let base = Duration::from_secs(30);
        assert_eq!(backoff.failure(base, None), Duration::from_secs(30));
        assert_eq!(backoff.failure(base, None), Duration::from_secs(60));
        assert_eq!(backoff.failure(base, None), Duration::from_secs(120));
        backoff.reset();
        assert_eq!(backoff.failure(base, None), Duration::from_secs(30));
    }

    #[test]
    fn provider_retry_after_is_honoured_beyond_the_normal_cap() {
        let mut backoff = RetryBackoff::default();
        assert_eq!(
            backoff.failure(Duration::from_secs(30), Some(Duration::from_secs(1_800))),
            Duration::from_secs(1_800)
        );
    }
}
