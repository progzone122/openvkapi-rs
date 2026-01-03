use derive_builder::Builder;
use serde::Serialize;

use crate::{Client, methods::ApiRequest, models::user::User};

pub struct UserMethods<'a> {
    client: &'a Client,
}

impl<'a> UserMethods<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }
    pub fn get(&'a self) -> ApiRequest<'a, GetParams, User> {
        ApiRequest::new(
            self.client,
            "users.get",
            GetParamsBuilder::default()
                .build()
                .unwrap()
        )
    }
}

#[derive(Debug, Builder, Serialize)]
#[builder(setter(into))]
pub struct GetParams {
    user_ids: String,
    
    #[builder(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<String>,
    
    #[builder(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<String>,
    
    #[builder(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<String>,
}