use serde::Serialize;
use crate::error::ApiError;
use crate::methods::{ApiRequest, RequestBuilder};

use crate::client::Client;
use crate::models::newsfeed::NewsFeedGetResponse;

pub struct NewsFeedMethods<'a> {
    client: &'a Client
}

impl<'a> NewsFeedMethods<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub fn get(&'a self) -> NewsFeedGetRequest<'a> {
        NewsFeedGetRequest::new(self.client)
    }
}

// get
#[derive(Debug, Serialize)]
pub struct NewsFeedGetRequest<'a> {
    #[serde(skip)]
    client: &'a Client,

    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<Vec<String>>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    start_from: Option<usize>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<usize>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<usize>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    extended: Option<usize>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "forGodSakePleaseDoNotReportAboutMyOnlineActivity")]
    hide_activity_flag: Option<bool>,
}

impl<'a> NewsFeedGetRequest<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self {
            client,
            fields: None,
            start_from: None,
            offset: None,
            count: None,
            extended: None,
            hide_activity_flag: None,
        }
    }

    pub fn fields(mut self, v: impl Into<Vec<String>>) -> Self {
        self.fields = Some(v.into());
        self
    }

    pub fn start_from(mut self, v: usize) -> Self {
        self.start_from = Some(v);
        self
    }

    pub fn offset(mut self, v: usize) -> Self {
        self.offset = Some(v);
        self
    }

    pub fn count(mut self, v: usize) -> Self {
        self.count = Some(v);
        self
    }

    pub fn extended(mut self, v: usize) -> Self {
        self.extended = Some(v);
        self
    }

    pub fn hide_activity(mut self) -> Self {
        self.hide_activity_flag = Some(true);
        self
    }

    pub async fn send(self) -> Result<NewsFeedGetResponse, ApiError> {
        ApiRequest::new(self.client, "newsfeed.get", self)
            .get()
            .send()
            .await
    }
}