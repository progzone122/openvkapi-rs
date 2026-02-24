use serde::Serialize;

use crate::methods::{ApiRequest, RequestBuilder};
use crate::models::wall::{CreateCommentResponse, WallGetByIdResponse, WallPostResponse};
use crate::utils::{self};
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

    /// Returns post(s) by pretty ID (like 1_3 or 32_3).
    ///
    /// # Params
    /// * `posts` (Vec<String>)
    /// * `fields` (Vec<String>)
    /// * `extended` (bool)
    ///
    /// # Example
    /// ```rust
    /// client
    ///     .wall()
    ///     .get_by_id(["2_20"])
    ///     .fields(["sex"]) // Эта хрень не реализована в апи, пока не трогайте
    ///     .extended(true)
    ///     .send()
    ///     .await;
    /// ```
    pub fn get_by_id<T, I>(&self, ids: I) -> GetByIdRequest<'a>
    where
        T: AsRef<str>,
        I: IntoIterator<Item = T>,
    {
        GetByIdRequest::new::<T, I>(self.client, utils::csv(ids))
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

    /// Adds a comment to a post on a user wall or community wall.
    ///
    /// # Params
    /// * owner_id
    /// * post_id
    /// * message
    /// * from_group
    /// * attachments
    ///
    /// # Example
    /// ```rust
    /// client
    ///    .wall()
    ///    .create_comment(user_id, post_id)
    ///    .message("Hello world from openvkapi-rs!")
    ///    .attachments(vec!["photo2_1"])
    ///    .send()
    ///    .await;
    /// ```
    /// https://github.com/OpenVK/docs/blob/master/docs/openvk_engine/api/methods/wall/createComment.md
    ///
    pub fn create_comment(&self, owner_id: usize, post_id: usize) -> CreateCommentRequest<'a> {
        CreateCommentRequest::new(self.client, owner_id, post_id)
    }

    /// Deletes a comment on a post on a user wall or community wall.
    ///
    /// # Params
    /// * comment_id (usize)
    ///
    /// # Example
    /// ```rust
    /// client
    ///     .wall()
    ///     .delete_comment(3)
    ///     .send()
    ///     .await;
    /// ```
    ///
    /// https://github.com/OpenVK/docs/blob/master/docs/openvk_engine/api/methods/wall/deleteComment.md
    ///
    pub fn delete_comment(
        &'a self,
        comment_id: usize,
    ) -> ApiRequest<'a, DeleteCommentParams, usize> {
        ApiRequest::new(
            self.client,
            "wall.deleteComment",
            DeleteCommentParams { comment_id },
        )
        .post()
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

// get_by_id
#[derive(Debug, Serialize)]
pub struct GetByIdRequest<'a> {
    #[serde(skip)]
    client: &'a Client,

    posts: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<String>,

    extended: u8,
}

impl<'a> GetByIdRequest<'a> {
    pub fn new<T, I>(client: &'a Client, post_ids: String) -> Self {
        Self {
            client,
            posts: post_ids,
            fields: None,
            extended: 0,
        }
    }

    pub fn fields<T, I>(mut self, v: impl Into<Vec<String>>) -> Self
    where
        T: AsRef<str>,
        I: IntoIterator<Item = T>,
    {
        self.fields = Some(utils::csv(v.into()));
        self
    }

    pub fn extended(mut self, v: bool) -> Self {
        self.extended = v.into();
        self
    }

    pub async fn send(self) -> Result<WallGetByIdResponse, ApiError> {
        ApiRequest::new(self.client, "wall.getById", self)
            .get()
            .post()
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

// createComment
#[derive(Debug, Serialize)]
pub struct CreateCommentRequest<'a> {
    #[serde(skip)]
    client: &'a Client,

    owner_id: usize,
    post_id: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    from_group: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    attachments: Option<String>,
}

impl<'a> CreateCommentRequest<'a> {
    pub fn new(client: &'a Client, owner_id: usize, post_id: usize) -> Self {
        Self {
            client,
            owner_id,
            post_id,
            message: None,
            from_group: None,
            attachments: None,
        }
    }

    pub fn message<T>(mut self, v: T) -> Self
    where
        T: Into<String>,
    {
        self.message = Some(v.into());
        self
    }

    pub fn from_group(mut self, v: usize) -> Self {
        self.from_group = Some(v);
        self
    }

    pub fn attachments<T, I>(mut self, v: I) -> Self
    where
        T: AsRef<str>,
        I: IntoIterator<Item = T>,
    {
        self.attachments = Some(utils::csv::<I, T>(v));
        self
    }

    pub async fn send(self) -> Result<CreateCommentResponse, ApiError> {
        ApiRequest::new(self.client, "wall.createComment", self)
            .get()
            .post()
            .send()
            .await
    }
}

// delete_comment
#[derive(Debug, Serialize)]
pub struct DeleteCommentParams {
    comment_id: usize,
}
