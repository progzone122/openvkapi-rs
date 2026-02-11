use serde::{Serialize, de::DeserializeOwned};

use crate::{
    error::ApiError,
    methods::RequestBuilder,
    models::{OpenVkErrorDetail, OpenVkResult},
};

#[derive(Debug)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    token: String,
    pub raw_path: bool,
    #[allow(dead_code)]
    client_name: String,
}

impl Client {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            ..Default::default()
        }
    }

    pub fn with_client_name(mut self, client_name: impl Into<String>) -> Self {
        self.client_name = client_name.into();
        self
    }

    pub fn set_token(&mut self, token: impl Into<String>) {
        self.token = token.into()
    }

    pub fn get_token(&self) -> &str {
        self.token.as_str()
    }

    pub async fn validate_token(&self) -> Result<bool, ApiError> {
        let resp = self.ovk().test().send().await?;
        Ok(resp.authorized)
    }
}

impl Default for Client {
    fn default() -> Self {
        Self {
            http: reqwest::Client::builder()
                .cookie_store(true)
                .user_agent("openvkapi-rs")
                .build()
                .unwrap_or_else(|_| reqwest::Client::new()),

            base_url: String::from("http://localhost:8080"),
            token: String::new(),
            raw_path: false,
            client_name: String::from("openvkapi-rs"),
        }
    }
}

impl Client {
    pub(crate) async fn get<T, P>(
        &self,
        method: &str,
        params: &P,
        raw_path: bool,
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

        let url = if raw_path {
            format!("{}/{}?{}", self.base_url, method, params_query)
        } else {
            format!("{}/method/{}?{}", self.base_url, method, params_query)
        };

        println!("[DBG] GET url: {:?}", &url);

        let response = self.http.get(&url).send().await?;
        let result = self.handle_response(response).await;
        match result {
            OpenVkResult::Success(t) => Ok(t),
            OpenVkResult::ApiError(err) => Err(ApiError::OpenVk {
                code: err.error_code,
                message: err.error_msg,
            }),
            OpenVkResult::InternalError(e) => Err(e),
        }
    }

    pub(crate) async fn post<T, P>(
        &self,
        method: &str,
        params: &P,
        raw_path: bool,
    ) -> Result<T, ApiError>
    where
        T: DeserializeOwned,
        P: Serialize,
    {
        let url = if raw_path {
            format!("{}/{}", self.base_url, method)
        } else {
            format!("{}/method/{}", self.base_url, method)
        };

        println!("[DBG] POST url: {:?}", &url);

        let mut form = serde_url_params::to_string(&params)
            .map_err(|e| ApiError::SerializationUrlencoded(e))?;

        if !self.token.is_empty() {
            if !form.is_empty() {
                form.push('&');
            }
            form.push_str(&format!("access_token={}", self.token));
        }

        let response = self
            .http
            .post(&url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(form)
            .send()
            .await?;

        let result = self.handle_response(response).await;
        match result {
            OpenVkResult::Success(t) => Ok(t),
            OpenVkResult::ApiError(err) => Err(ApiError::OpenVk {
                code: err.error_code,
                message: err.error_msg,
            }),
            OpenVkResult::InternalError(e) => Err(e),
        }
    }

    async fn handle_response<T: DeserializeOwned>(
        &self,
        response: reqwest::Response,
    ) -> OpenVkResult<T> {
        let text = match response.text().await {
            Ok(t) => t,
            Err(e) => return OpenVkResult::InternalError(ApiError::Request(e)),
        };

        println!("[DBG] RAW RESPONSE: {}", text);

        // Если есть error - это OpenVK API error
        let value: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(e) => return OpenVkResult::InternalError(ApiError::Serialization(e)),
        };

        // СНАЧАЛА ловим ПЛОСКУЮ ошибку OpenVK
        if value.get("error_code").is_some() {
            match serde_json::from_value::<OpenVkErrorDetail>(value.clone()) {
                Ok(err) => return OpenVkResult::ApiError(err),
                Err(e) => return OpenVkResult::InternalError(ApiError::Serialization(e)),
            }
        }

        // проверяем на поле { "error": {...} }s
        if let Some(err) = value.get("error") {
            match serde_json::from_value::<OpenVkErrorDetail>(err.clone()) {
                Ok(err) => return OpenVkResult::ApiError(err),
                Err(e) => return OpenVkResult::InternalError(ApiError::Serialization(e)),
            }
        }

        // Стандартный ответ { response: ... }
        if let Some(resp) = value.get("response") {
            match serde_json::from_value::<T>(resp.clone()) {
                Ok(data) => return OpenVkResult::Success(data),
                Err(e) => return OpenVkResult::InternalError(ApiError::Serialization(e)),
            }
        }

        // Плоский ответ (/token и подобные)
        match serde_json::from_value::<T>(value) {
            Ok(data) => OpenVkResult::Success(data),
            Err(e) => OpenVkResult::InternalError(ApiError::Serialization(e)),
        }
    }
}
