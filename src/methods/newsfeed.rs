use crate::error::ApiError;
use crate::methods::{ApiRequest, RequestBuilder};
use serde::Serialize;

use crate::client::Client;
use crate::models::newsfeed::NewsFeedGetResponse;

pub struct NewsFeedMethods<'a> {
    client: &'a Client,
}

impl<'a> NewsFeedMethods<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Returns posts from newsfeed.
    ///
    /// # Parameters
    ///
    /// * `fields(Vec<String>)` - list of fields to include.
    /// * `start_from(usize)` - starting position.
    /// * `offset(usize)` - offset from the beginning.
    /// * `count(usize)` - number of posts to return.
    /// * `extended(usize)` - return extended response.
    /// * `hide_activity_flag()` - hide activity.
    ///
    /// # Example
    ///
    /// ```
    /// let client = Client::new("http://localhost:8080");
    /// let posts = client.newsfeed()
    ///     .get()
    ///     .count(10)
    ///     .send()
    ///     .await
    ///     .unwrap();
    /// ```
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/newsfeed/get
    ///
    pub fn get(&'a self) -> NewsFeedGetRequest<'a> {
        NewsFeedGetRequest::new(self.client)
    }

    /// Same as get, but this time it outputs global feed.
    ///
    /// # Parameters
    ///
    /// * `fields(Vec<String>)` - list of fields to include.
    /// * `start_from(usize)` - starting position.
    /// * `offset(usize)` - offset from the beginning.
    /// * `count(usize)` - number of posts to return.
    /// * `extended(usize)` - return extended response.
    /// * `rss()` - receive RSS instead of JSON in response.
    ///
    /// # Example
    ///
    /// ```
    /// let client = Client::new("http://localhost:8080");
    /// let posts = client.newsfeed()
    ///     .get_global()
    ///     .count(2)
    ///     .offset(1)
    ///     .send()
    ///     .await
    ///     .unwrap();
    /// ```
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/newsfeed/get
    ///
    pub fn get_global(&'a self) -> NewsFeedGetGlobalRequest<'a> {
        NewsFeedGetGlobalRequest::new(self.client)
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

    /// Sets which fields to include in the response.
    pub fn fields(mut self, v: impl Into<Vec<String>>) -> Self {
        self.fields = Some(v.into());
        self
    }

    /// Sets the starting position for newsfeed posts.
    pub fn start_from(mut self, v: usize) -> Self {
        self.start_from = Some(v);
        self
    }

    /// Sets the offset from the start.
    pub fn offset(mut self, v: usize) -> Self {
        self.offset = Some(v);
        self
    }

    /// Sets how many posts to return.
    pub fn count(mut self, v: usize) -> Self {
        self.count = Some(v);
        self
    }

    /// Enables extended response.
    pub fn extended(mut self, v: usize) -> Self {
        self.extended = Some(v);
        self
    }

    /// Hides user's online activity.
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

// getGlobal
#[derive(Debug, Serialize)]
pub struct NewsFeedGetGlobalRequest<'a> {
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

    rss: u8,
}

impl<'a> NewsFeedGetGlobalRequest<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self {
            client,
            fields: None,
            start_from: None,
            offset: None,
            count: None,
            extended: None,
            rss: 0,
        }
    }

    /// Sets which fields to include in the response.
    pub fn fields(mut self, v: impl Into<Vec<String>>) -> Self {
        self.fields = Some(v.into());
        self
    }

    /// Sets the starting position for newsfeed posts.
    pub fn start_from(mut self, v: usize) -> Self {
        self.start_from = Some(v);
        self
    }

    /// Sets the offset from the start.
    pub fn offset(mut self, v: usize) -> Self {
        self.offset = Some(v);
        self
    }

    /// Sets how many posts to return.
    pub fn count(mut self, v: usize) -> Self {
        self.count = Some(v);
        self
    }

    /// Enables extended response.
    pub fn extended(mut self, v: usize) -> Self {
        self.extended = Some(v);
        self
    }

    /// Receive RSS instead of JSON in response.
    pub fn rss(mut self) -> Self {
        self.rss = 1;
        self
    }

    pub async fn send(self) -> Result<NewsFeedGetResponse, ApiError> {
        ApiRequest::new(self.client, "newsfeed.getGlobal", self)
            .get()
            .send()
            .await
    }
}
