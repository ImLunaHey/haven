mod auth;
mod client;
mod latest_trophy;
mod models;
mod observations;
mod overview;
mod rate_limit;

use std::time::Duration;
use thiserror::Error;

pub use client::PsnClient;
pub use latest_trophy::LatestTrophy;
pub use models::{AccountSnapshot, Presence};
pub use observations::{PsnDevice, devices};
pub use overview::PsnOverview;

pub fn overview(account: &AccountSnapshot, presence: &Presence) -> PsnOverview {
    overview::from_snapshot(account, presence)
}

#[derive(Debug, Error)]
pub enum PsnError {
    #[error("PlayStation Network authentication failed: {0}")]
    Authentication(String),
    #[error("PlayStation Network request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("PlayStation Network returned {status}")]
    Service {
        status: reqwest::StatusCode,
        retry_after: Option<Duration>,
    },
    #[error("PlayStation Network returned an invalid response: {0}")]
    InvalidResponse(String),
}

impl PsnError {
    pub fn requires_new_credential(&self) -> bool {
        matches!(self, Self::Authentication(_))
    }

    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            Self::Service { retry_after, .. } => *retry_after,
            _ => None,
        }
    }
}

fn service_error(response: &reqwest::Response) -> PsnError {
    let retry_after = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .map(|seconds| Duration::from_secs(seconds.clamp(1, 3_600)));
    PsnError::Service {
        status: response.status(),
        retry_after,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_errors_expose_bounded_retry_guidance() {
        let error = PsnError::Service {
            status: reqwest::StatusCode::TOO_MANY_REQUESTS,
            retry_after: Some(Duration::from_secs(120)),
        };
        assert_eq!(error.retry_after(), Some(Duration::from_secs(120)));
        assert!(!error.requires_new_credential());
    }
}
