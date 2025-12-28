#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("JSON parsing failed: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("API returned an error: {code} - {message}")]
    OpenVk { code: i32, message: String },

    #[error("Builder error: {0}")]
    Builder(String),

    #[error("Unknown error")]
    Unknown,
}