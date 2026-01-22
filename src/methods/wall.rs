use serde::Serialize;

use crate::methods::{ApiRequest, RequestBuilder};
use crate::models::wall::WallPostResponse;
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

    /// Creates post on wall.
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/wall/post
    pub fn post(&self, owner_id: usize, message: impl Into<String>) -> WallPostRequest<'a> {
        WallPostRequest::new(self.client, owner_id, message.into())
    }

    /// Deletes post.
    ///
    /// Returns 1 if success.
    ///
    /// # Params
    /// * owner_id (usize) - Owner id
    /// * post_id (usize) - Post id
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/wall/delete

    pub fn delete(&self, owner_id: usize, post_id: usize) -> ApiRequest<'a, WallDeleteRequest, u8> {
        // Будет падать с ошибкой пока в ovk api не сделают чтобы возврощало JSON.
        ApiRequest::new(
            self.client,
            "wall.delete",
            WallDeleteRequest { owner_id, post_id },
        )
    }
}

// get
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

// post
#[derive(Debug, Serialize)]
pub struct WallPostRequest<'a> {
    #[serde(skip)]
    pub client: &'a Client,

    pub owner_id: usize,

    pub message: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_group: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_id: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub lat: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub long: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub place_name: Option<String>,
}

impl<'a> WallPostRequest<'a> {
    pub fn new(client: &'a Client, owner_id: usize, message: String) -> Self {
        Self {
            client,
            owner_id,
            message,
            from_group: None,
            signed: None,
            attachments: None,
            post_id: None,
            lat: None,
            long: None,
            place_name: None,
        }
    }

    /// Is from group or no
    pub fn from_group(mut self, is_group: bool) -> Self {
        self.from_group = Some(is_group);
        self
    }

    /// Is signed or no
    pub fn signed(mut self, is_signed: bool) -> Self {
        self.signed = Some(is_signed);
        self
    }

    /// Attachments, like `photo12827_117`, `video14812_1`, `audio1_45`
    pub fn attachments(mut self, attachments: impl Into<Vec<String>>) -> Self {
        self.attachments = Some(attachments.into());
        self
    }

    /// Postes post from suggested
    pub fn post_id(mut self, id: usize) -> Self {
        self.post_id = Some(id);
        self
    }

    /// Latitude and longitude of geopoint
    pub fn geopoint(mut self, lat: f64, long: f64) -> Self {
        self.lat = Some(lat);
        self.long = Some(long);
        self
    }

    /// Custom name of geopoint
    pub fn place_name(mut self, name: impl Into<String>) -> Self {
        self.place_name = Some(name.into());
        self
    }

    pub async fn send(self) -> Result<WallPostResponse, ApiError> {
        ApiRequest::new(self.client, "wall.post", self)
            .get()
            .send()
            .await
    }
}

// post
#[derive(Debug, Serialize)]
pub struct WallDeleteRequest {
    owner_id: usize,
    post_id: usize,
}
