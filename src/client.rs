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
   
        let mut params_query = serde_url_params::to_string(&params)
            .map_err(|e| ApiError::SerializationUrlencoded(e))?;
        
        if !self.token.is_empty() {
            if !params_query.is_empty() {
                params_query.push('&');
            }
            params_query.push_str(&format!("access_token={}", self.token));
        }
        
        let url = format!("{}/method/{}?{}", self.base_url, method, params_query);
        
        println!("[DBG] builded url: {:?}", &url);

        let response = self.http.get(&url).send().await?;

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
