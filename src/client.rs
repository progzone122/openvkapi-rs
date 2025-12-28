use serde::{Serialize, de::DeserializeOwned};

use crate::{error::ApiError, models::OpenVkResponse};

#[derive(Debug)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    token: String,
}

impl Client {
    pub fn new(token: String, base_url: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url,
            token,
        }
    }

    pub(crate) async fn call<T, P>(
        &self,
        method: &str,
        params: &P,
    ) -> Result<T, ApiError>
    where
        T: DeserializeOwned,
        P: Serialize,
    {
        let url = format!("{}/method/{}", self.base_url, method);

        let response = self
            .http
            .get(&url)
            .query(&[("access_token", &self.token)])
            .query(params)
            .send()
            .await?;

        let text = response.text().await?;

        let full_response: OpenVkResponse<T> = serde_json::from_str(&text).map_err(|e| {
            eprintln!("DEBUG: JSON Parse Error.\nRaw body: {}", text);
            ApiError::Serialization(e)
        })?;

        if let Some(err) = full_response.error {
            return Err(ApiError::OpenVk {
                code: err.error_code,
                message: err.error_msg,
            });
        }

        full_response.response.ok_or_else(|| {
            ApiError::Serialization(serde::de::Error::custom("Missing response field"))
        })
    }
}
