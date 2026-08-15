use serde::Deserialize;

use super::{Client, NukiError, client::OperationResult};

impl Client {
    pub async fn ensure_callback(&self, callback_url: &str) -> Result<(), NukiError> {
        if callback_url.is_empty() {
            return Ok(());
        }
        let callbacks = self.callbacks().await?;
        if callbacks
            .iter()
            .any(|callback| callback.url == callback_url)
        {
            return Ok(());
        }
        if callbacks.len() >= 3 {
            return Err(NukiError::Rejected(
                "all three bridge callback slots are occupied".into(),
            ));
        }
        let response: OperationResult = serde_json::from_value(
            self.get_json("callback/add", &[("url", callback_url.into())])
                .await?,
        )
        .map_err(|_| NukiError::InvalidResponse("callback result is malformed".into()))?;
        checked_result(response, "callback was rejected")
    }

    pub async fn remove_callback(&self, callback_url: &str) -> Result<(), NukiError> {
        let callbacks = self.callbacks().await?;
        for callback in callbacks
            .into_iter()
            .filter(|callback| callback.url == callback_url)
        {
            let response: OperationResult = serde_json::from_value(
                self.get_json("callback/remove", &[("id", callback.id.to_string())])
                    .await?,
            )
            .map_err(|_| NukiError::InvalidResponse("callback removal is malformed".into()))?;
            checked_result(response, "callback removal failed")?;
        }
        Ok(())
    }

    async fn callbacks(&self) -> Result<Vec<Callback>, NukiError> {
        let value = self.get_json("callback/list", &[]).await?;
        serde_json::from_value::<CallbackList>(value)
            .map(|value| value.callbacks)
            .map_err(|_| NukiError::InvalidResponse("callback list is malformed".into()))
    }
}

fn checked_result(result: OperationResult, fallback: &str) -> Result<(), NukiError> {
    if result.success {
        Ok(())
    } else {
        Err(NukiError::Rejected(
            result.message.unwrap_or_else(|| fallback.into()),
        ))
    }
}

#[derive(Debug, Deserialize)]
struct CallbackList {
    #[serde(default)]
    callbacks: Vec<Callback>,
}

#[derive(Debug, Deserialize)]
struct Callback {
    id: u8,
    url: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_callback_results_keep_the_bridge_message() {
        let error = checked_result(
            OperationResult {
                success: false,
                message: Some("callback list full".into()),
            },
            "fallback",
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "Nuki bridge rejected the operation: callback list full"
        );
    }
}
