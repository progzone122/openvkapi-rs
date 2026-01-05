use serde::Deserialize;

use crate::models::OpenVkErrorDetail;

#[derive(Debug, Deserialize)]
pub struct AuthResponse {
    #[serde(default)]
    pub access_token: Option<String>,
    #[serde(default)]
    pub expires_in: Option<u16>,
    #[serde(default)]
    pub user_id: Option<usize>,
    #[serde(default)]
    pub is_stale: Option<bool>,
    #[serde(default)]
    pub secret: Option<String>,
    
    #[serde(flatten)]
    pub error: Option<OpenVkErrorDetail>
}

