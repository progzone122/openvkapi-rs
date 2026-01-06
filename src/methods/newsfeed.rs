use derive_builder::Builder;
use serde::Serialize;

use crate::client::Client;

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
pub struct NewsFeedGetRequest<'a> {
    client: &'a Client,
    builder: NewsFeedGetParamsBuilder,
}

#[derive(Debug, Default, Builder, Serialize)]
#[builder(
    setter(into, strip_option),
    default
)]
pub struct NewsFeedGetParams {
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
    for_god_sake_please_do_not_report_about_my_online_activity: Option<bool>
}

impl<'a> NewsFeedGetRequest<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self {
            client,
            builder: NewsFeedGetParamsBuilder::default(),
        }
    }
    
    pub fn fields(mut self, v: impl Into<Vec<String>>) -> Self {
        self.builder.fields(v);
        self
    }
    
    pub fn start_from(mut self, v: usize) -> Self {
        self.builder.start_from(v);
        self
    }
    
    pub fn offset(mut self, v: usize) -> Self {
        self.builder.offset(v);
        self
    }
    
    pub fn count(mut self, v: usize) -> Self {
        self.builder.count(v);
        self
    }
    
    pub fn extended(mut self, v: usize) -> Self {
        self.builder.extended(v);
        self
    }
    
    pub fn hide_activity(mut self) -> Self {
        self.builder.for_god_sake_please_do_not_report_about_my_online_activity(true);
        self
    }
}