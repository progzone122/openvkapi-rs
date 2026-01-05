use serde::{Serialize, de::DeserializeOwned};

use crate::{error::ApiError, methods::RequestBuilder, models::OpenVkResponse};

#[derive(Debug)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    token: String,
    pub raw_path: bool,
    #[allow(dead_code)]
    client_name: String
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
    
    pub async fn validate_token(&self) -> Result<bool, ApiError> {
        let resp = self.ovk().test().send().await?;
        Ok(resp.authorized)
    }
}

impl Default for Client {
    fn default() -> Self {
        Self {
            http: reqwest::Client::new(),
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
        raw_path: bool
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
        self.handle_response(response).await
    }

    pub(crate) async fn post<T, P>(
        &self,
        method: &str,
        params: &P,
        raw_path: bool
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

        let response = self.http
            .post(&url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(form)
            .send()
            .await?;
            
        self.handle_response(response).await
    }
    
    pub(crate) async fn get_raw<T, P>(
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

        println!("[DBG] GET RAW url: {:?}", &url);

        let response = self.http.get(&url).send().await?;
        let text = response.text().await?;
        Ok(serde_json::from_str(&text)?)
    }

    pub(crate) async fn post_raw<T, P>(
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

        println!("[DBG] POST RAW url: {:?}", &url);

        let mut form = serde_url_params::to_string(&params)
            .map_err(|e| ApiError::SerializationUrlencoded(e))?;
        
        if !self.token.is_empty() {
            if !form.is_empty() {
                form.push('&');
            }
            form.push_str(&format!("access_token={}", self.token));
        }

        let response = self.http
            .post(&url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(form)
            .send()
            .await?;
        
        let text = response.text().await?;
        Ok(serde_json::from_str(&text)?)
    }
    
    async fn handle_response<T: DeserializeOwned>(
        &self,
        response: reqwest::Response,
    ) -> Result<T, ApiError> {
        let text = response.text().await?;
        
        println!("{:#?}", &text);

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