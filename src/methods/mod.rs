pub mod ovk;
pub mod user;

use std::marker::PhantomData;

use async_trait::async_trait;
use serde::Serialize;

use crate::{client::Client, error::ApiError, methods::ovk::OvkMethods, methods::user::UserMethods};

impl Client {
    pub fn ovk(&self) -> OvkMethods<'_> {
        OvkMethods::new(self)
    }
    pub fn user(&self) -> UserMethods<'_> {
        UserMethods::new(self)
    }
}

#[async_trait::async_trait]
pub trait RequestBuilder {
    type Response;

    async fn send(self) -> Result<Self::Response, ApiError>;
}

pub struct ApiRequest<'a, P, R> {
    pub(crate) client: &'a Client,
    pub(crate) method: &'static str,
    pub(crate) params: P,
    _response: std::marker::PhantomData<R>,
}

impl<'a, P, R> ApiRequest<'a, P, R> {
    pub fn new(client: &'a Client, method: &'static str, params: P) -> Self {
        Self {
            client,
            method,
            params,
            _response: PhantomData
        }
    }
}

#[async_trait]
impl<'a, P, R> RequestBuilder for ApiRequest<'a, P, R>
where
    P: Serialize + Send + Sync,
    R: serde::de::DeserializeOwned + Send,
{
    type Response = R;

    async fn send(self) -> Result<Self::Response, ApiError> {
        self.client.call(self.method, &self.params).await
    }
}