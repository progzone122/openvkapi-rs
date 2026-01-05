use derive_builder::Builder;
use serde::Serialize;

use crate::Client;

pub struct UsersMethods<'a> {
    client: &'a Client,
}

impl<'a> UsersMethods<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }
    pub fn get(&'a self, user_ids: Vec<usize>) -> GetRequest<'a>
    {   
        let user_ids_str = user_ids
            .into_iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(",");
        
        GetRequest::new(self.client, user_ids_str)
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

pub struct GetRequest<'a> {
    client: &'a Client,
    pub builder: GetParamsBuilder
}

impl<'a> GetRequest<'a> {
    pub fn new(client: &'a Client, user_ids: String) -> Self
    {
        Self {
            client,
            builder: GetParamsBuilder { 
                user_ids: Some(user_ids),
                ..Default::default() 
            }
        }
    }
}