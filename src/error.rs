#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("Builder error: {0}")]
    BuilderError(Box<dyn std::error::Error + Send + Sync>),
    
    #[error("HTTP request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("JSON parsing failed: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("SerializationUrlencoded error: {0}")]
    SerializationUrlencoded(#[from] serde_url_params::Error),

    #[error("API returned an error: {code} - {message}")]
    OpenVk { code: i32, message: String },

    #[error("Builder error: {0}")]
    Builder(String),

    #[error("Unknown error")]
    Unknown,
}