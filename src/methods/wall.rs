use serde::Serialize;

use crate::methods::{ApiRequest, RequestBuilder};
use crate::{Client, error::ApiError, models::wall::WallGetResponse};

pub struct WallMethods<'a> {
    client: &'a Client,
}

impl<'a> WallMethods<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Returns the posts on the wall.
    ///
    /// # Parameters
    ///
    /// * `offset(usize)` - offset from the beginning.
    /// * `count(usize)` - default 30.
    /// * `extended()` - also return profile info.
    ///
    /// # Example
    ///
    /// ```
    /// let client = Client::new("http://localhost:8080");
    /// let posts = client.wall()
    ///     .get()
    ///     .count(2)
    ///     .offset(1)
    ///     .send()
    ///     .await
    ///     .unwrap();
    /// ```
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/wall/get
    ///
    pub fn get(&self, owner_id: usize) -> WallGetRequest<'a> {
        WallGetRequest::new(self.client, owner_id)
    }
}

#[derive(Debug, Serialize)]
pub struct WallGetRequest<'a> {
    #[serde(skip)]
    client: &'a Client,

    owner_id: usize,

    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    extended: Option<u8>,
}

impl<'a> WallGetRequest<'a> {
    pub fn new(client: &'a Client, owner_id: usize) -> Self {
        Self {
            client,
            owner_id,
            offset: None,
            count: None,
            extended: None,
        }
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
    pub fn extended(mut self) -> Self {
        self.extended = Some(1);
        self
    }

    pub async fn send(self) -> Result<WallGetResponse, ApiError> {
        ApiRequest::new(self.client, "wall.get", self)
            .get()
            .send()
            .await
    }
}
