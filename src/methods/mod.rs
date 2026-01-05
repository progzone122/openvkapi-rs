pub mod auth;
pub mod ovk;
pub mod users;

use std::marker::PhantomData;

use async_trait::async_trait;
use serde::Serialize;

use crate::{client::Client, error::ApiError, methods::{auth::AuthMethods, ovk::OvkMethods, users::UsersMethods}};

impl Client {
    pub fn auth(&self) -> AuthMethods<'_> {
        AuthMethods::new(self)
    }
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
    // GetRaw,
    // PostRaw
}

#[async_trait::async_trait]
pub trait RequestBuilder {
    type Response;

    async fn send(self) -> Result<Self::Response, ApiError>;
}

pub struct ApiRequest<'a, P, R> {
    pub(crate) client: &'a Client,
    pub(crate) method: &'static str,
    pub(crate) params: Option<P>,
    pub(crate) http_method: HttpMethod,
    pub(crate) raw_path: bool,
    _response: std::marker::PhantomData<R>,
}

impl<'a, P, R> ApiRequest<'a, P, R> {
    pub fn new(client: &'a Client, method: &'static str, params: impl Into<Option<P>>) -> Self {
        Self {
            client,
            method,
            params: params.into(),
            http_method: HttpMethod::Get,
            raw_path: false,
            _response: PhantomData
        }
    }
    
    pub fn post(mut self) -> Self {
        self.http_method = HttpMethod::Post;
        self
    }
    
    // pub fn post_raw(mut self) -> Self {
    //     self.http_method = HttpMethod::PostRaw;
    //     self
    // }
    
    pub fn get(mut self) -> Self {
        self.http_method = HttpMethod::Get;
        self
    }
    
    // pub fn get_raw(mut self) -> Self {
    //     self.http_method = HttpMethod::GetRaw;
    //     self
    // }
    
    pub fn raw_path(mut self) -> Self {
        self.raw_path = true;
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
            HttpMethod::Get => self.client.get(self.method, &self.params, self.raw_path).await,
            HttpMethod::Post => self.client.post(self.method, &self.params, self.raw_path).await,
            // HttpMethod::GetRaw => self.client.get_raw(self.method, &self.params, self.raw_path).await,
            // HttpMethod::PostRaw => self.client.post_raw(self.method, &self.params, self.raw_path).await,
        }
    }
}