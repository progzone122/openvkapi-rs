pub mod ovk;
pub mod users;

use std::marker::PhantomData;

use async_trait::async_trait;
use serde::Serialize;

use crate::{client::Client, error::ApiError, methods::ovk::OvkMethods, methods::users::UsersMethods};

impl Client {
    pub fn ovk(&self) -> OvkMethods<'_> {
        OvkMethods::new(self)
    }
    pub fn users(&self) -> UsersMethods<'_> {
        UsersMethods::new(self)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum HttpMethod {
    Get,
    Post,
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
    pub(crate) http_method: HttpMethod,
    _response: std::marker::PhantomData<R>,
}

impl<'a, P, R> ApiRequest<'a, P, R> {
    pub fn new(client: &'a Client, method: &'static str, params: P) -> Self {
        Self {
            client,
            method,
            params,
            http_method: HttpMethod::Get,
            _response: PhantomData
        }
    }
    
    pub fn post(mut self) -> Self {
        self.http_method = HttpMethod::Post;
        self
    }
    
    pub fn get(mut self) -> Self {
        self.http_method = HttpMethod::Get;
        self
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
        match self.http_method {
            HttpMethod::Get => self.client.get(self.method, &self.params).await,
            HttpMethod::Post => self.client.post(self.method, &self.params).await,
        }
    }
}