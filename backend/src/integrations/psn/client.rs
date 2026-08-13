use std::time::Duration;

use reqwest::{Client, header, redirect::Policy};
use serde::de::DeserializeOwned;

use super::{
    AccountSnapshot, Presence, PsnError, auth,
    latest_trophy::{self, TrophyListResponse, TrophyTitlesResponse},
    models::{AccountDevicesResponse, PresenceResponse, Profile, TrophySummary},
    rate_limit::RequestPacer,
    service_error,
};

const USER_BASE_URL: &str = "https://m.np.playstation.com/api/userProfile/v1/internal/users";
const DEVICE_URL: &str = "https://dms.api.playstation.com/api/v1/devices/accounts/me";
const TROPHY_URL: &str = "https://m.np.playstation.com/api/trophy/v1/users/me/trophySummary";
const TROPHY_API_URL: &str = "https://m.np.playstation.com/api/trophy/v1";

pub struct PsnClient {
    http: Client,
    auth_http: Client,
    credentials: auth::Credentials,
    pacer: RequestPacer,
}

impl PsnClient {
    pub async fn connect(npsso: &str, timeout_seconds: u64) -> Result<Self, PsnError> {
        let http = Client::builder()
            .timeout(Duration::from_secs(timeout_seconds))
            .build()?;
        let auth_http = Client::builder()
            .timeout(Duration::from_secs(timeout_seconds))
            .redirect(Policy::none())
            .build()?;
        let pacer = RequestPacer::default();
        let credentials = auth::authenticate(&auth_http, &pacer, npsso).await?;
        Ok(Self {
            http,
            auth_http,
            credentials,
            pacer,
        })
    }

    pub async fn account_snapshot(&mut self) -> Result<AccountSnapshot, PsnError> {
        let token = self.access_token().await?;
        let devices = self
            .get::<AccountDevicesResponse>(
                DEVICE_URL,
                &token,
                &[
                    ("includeFields", "device,systemData"),
                    ("platform", "PS5,PS4,PS3,PSVita"),
                ],
            )
            .await?;
        valid_account_id(&devices.account_id)?;
        let profile_url = format!("{USER_BASE_URL}/{}/profiles", devices.account_id);
        let profile = self.get::<Profile>(&profile_url, &token, &[]);
        let trophies = self.get::<TrophySummary>(TROPHY_URL, &token, &[]);
        let (profile, trophies) = tokio::try_join!(profile, trophies)?;
        let latest_trophy = match self.latest_trophy(&token).await {
            Ok(latest) => latest,
            Err(error) => {
                tracing::warn!(%error, "PlayStation latest-trophy refresh failed");
                None
            }
        };
        Ok(AccountSnapshot {
            account_id: devices.account_id,
            devices: devices.account_devices,
            profile,
            trophies,
            latest_trophy,
        })
    }

    async fn latest_trophy(
        &self,
        token: &str,
    ) -> Result<Option<latest_trophy::LatestTrophy>, PsnError> {
        let titles = self
            .get::<TrophyTitlesResponse>(
                &format!("{TROPHY_API_URL}/users/me/trophyTitles"),
                token,
                &[("limit", "800")],
            )
            .await?;
        let Some(title) = latest_trophy::latest_earned_title(&titles) else {
            return Ok(None);
        };
        valid_trophy_path_part(&title.np_communication_id)?;
        valid_trophy_path_part(&title.np_service_name)?;
        let earned_url = format!(
            "{TROPHY_API_URL}/users/me/npCommunicationIds/{}/trophyGroups/all/trophies",
            title.np_communication_id
        );
        let definitions_url = format!(
            "{TROPHY_API_URL}/npCommunicationIds/{}/trophyGroups/all/trophies",
            title.np_communication_id
        );
        let query = [
            ("npServiceName", title.np_service_name.as_str()),
            ("limit", "800"),
        ];
        let earned = self.get::<TrophyListResponse>(&earned_url, token, &query);
        let definitions = self.get::<TrophyListResponse>(&definitions_url, token, &query);
        let (earned, definitions) = tokio::try_join!(earned, definitions)?;
        Ok(latest_trophy::resolve(title, &earned, &definitions))
    }

    pub async fn presence(&mut self, account_id: &str) -> Result<Presence, PsnError> {
        valid_account_id(account_id)?;
        let token = self.access_token().await?;
        let url = format!("{USER_BASE_URL}/{account_id}/basicPresences");
        Ok(self
            .get::<PresenceResponse>(&url, &token, &[("type", "primary")])
            .await?
            .basic_presence)
    }

    async fn access_token(&mut self) -> Result<String, PsnError> {
        if auth::needs_refresh(&self.credentials) {
            auth::refresh(&self.auth_http, &self.pacer, &mut self.credentials).await?;
        }
        Ok(self.credentials.access_token.clone())
    }

    async fn get<T: DeserializeOwned>(
        &self,
        url: &str,
        token: &str,
        query: &[(&str, &str)],
    ) -> Result<T, PsnError> {
        self.pacer.wait().await;
        let response = self
            .http
            .get(url)
            .query(query)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::ACCEPT, "application/json")
            .header(header::CONTENT_TYPE, "application/json")
            .send()
            .await?;
        if matches!(
            response.status(),
            reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN
        ) {
            return Err(PsnError::Authentication(
                "the saved credential is no longer authorised".into(),
            ));
        }
        if !response.status().is_success() {
            return Err(service_error(&response));
        }
        response
            .json::<T>()
            .await
            .map_err(|error| PsnError::InvalidResponse(error.to_string()))
    }
}

fn valid_account_id(account_id: &str) -> Result<(), PsnError> {
    if !account_id.is_empty() && account_id.bytes().all(|value| value.is_ascii_digit()) {
        Ok(())
    } else {
        Err(PsnError::InvalidResponse(
            "invalid account identifier".into(),
        ))
    }
}

fn valid_trophy_path_part(value: &str) -> Result<(), PsnError> {
    if !value.is_empty()
        && value
            .bytes()
            .all(|value| value.is_ascii_alphanumeric() || value == b'_')
    {
        Ok(())
    } else {
        Err(PsnError::InvalidResponse(
            "invalid trophy identifier".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_numeric_account_ids_can_enter_request_paths() {
        assert!(valid_account_id("1234567890123456789").is_ok());
        assert!(valid_account_id("").is_err());
        assert!(valid_account_id("../profiles").is_err());
    }

    #[test]
    fn only_safe_trophy_identifiers_can_enter_request_paths() {
        assert!(valid_trophy_path_part("NPWR12345_00").is_ok());
        assert!(valid_trophy_path_part("trophy2").is_ok());
        assert!(valid_trophy_path_part("../trophies").is_err());
        assert!(valid_trophy_path_part("").is_err());
    }
}
