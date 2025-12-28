pub mod ovk;

use crate::{client::Client, error::ApiError, methods::ovk::OvkCategory};

impl Client {
    pub fn ovk(&self) -> OvkCategory<'_> {
        OvkCategory::new(self)
    }
}

#[async_trait::async_trait]
pub trait RequestBuilder {
    type Response;

    async fn send(self) -> Result<Self::Response, ApiError>;
}
