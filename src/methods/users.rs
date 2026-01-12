use serde::Serialize;

use crate::{Client, error::ApiError, methods::{ApiRequest, RequestBuilder}, models::user::User, utils};

pub struct UsersMethods<'a> {
    client: &'a Client,
}

impl<'a> UsersMethods<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }
    
    /// Returns information about user or users.
    /// 
    /// https://docs.ovk.to/openvk_engine/api/methods/users/get/
    pub fn get(&'a self, user_ids: Vec<usize>) -> GetRequest<'a>
    {   
        let user_ids_str: Vec<String> = user_ids.into_iter().map(|n| n.to_string()).collect();
        
        GetRequest::new(self.client, utils::csv(user_ids_str))
    }
    
    ///
    /// Returns the followers of user.
    /// count default == 100
    /// 
    /// https://docs.ovk.to/openvk_engine/api/methods/users/getFollowers/
    pub fn get_followers(&'a self, user_id: usize) -> GetFollowersRequest<'a>
    {           
        GetFollowersRequest::new(self.client, user_id.to_string())
    }
    
    ///
    /// Searches the users by name, surname or bio, and returns the list.
    /// https://docs.ovk.to/openvk_engine/api/methods/users/search/
    /// 
    pub fn search(&'a self, q: impl Into<String>) -> SearchRequest<'a> {
        SearchRequest::new(self.client, q.into())
    }
}

#[derive(Debug, Serialize)]
pub struct GetRequest<'a> {
    #[serde(skip)]
    client: &'a Client,

    user_ids: String,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<String>,
}

impl<'a> GetRequest<'a> {
    pub fn new(client: &'a Client, user_ids: String) -> Self
    {
        Self {
            client,
            user_ids,
            fields: None,
            offset: None,
            count: None,
        }
    }
    pub fn fields(mut self, fields: Vec<String>) -> Self {
        self.fields = Some(utils::csv(fields));
        self
    }
    
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset.to_string());
        self
    }
    
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count.to_string());
        self
    }
    
    pub async fn send(self) -> Result<Vec<User>, ApiError> {
        ApiRequest::new(self.client, "users.get", self)
            .get()
            .send()
            .await
    }
}

#[derive(Debug, Serialize)]
pub struct GetFollowersRequest<'a> {
    #[serde(skip)]
    client: &'a Client,

    user_id: String,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<String>,
}

impl<'a> GetFollowersRequest<'a> {
    pub fn new(client: &'a Client, user_id: String) -> Self
    {
        Self {
            client,
            user_id,
            fields: None,
            offset: None,
            count: None,
        }
    }
    
    pub fn fields(mut self, fields: Vec<String>) -> Self {
        self.fields = Some(utils::csv(fields));
        self
    }
    
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset.to_string());
        self
    }
    
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count.to_string());
        self
    }
    
    pub async fn send(self) -> Result<Vec<User>, ApiError> {
        ApiRequest::new(self.client, "users.getFollowers", self)
            .get()
            .send()
            .await
    }
}

#[derive(Debug, Serialize)]
pub struct SearchRequest<'a> {
    #[serde(skip)]
    client: &'a Client,

    q: String,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    city: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    hometown: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    sex: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    online: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    sort: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    polit_views: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    fav_music: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    fav_shows: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    fav_books: Option<String>
}

impl<'a> SearchRequest<'a> {
    pub fn new(client: &'a Client, q: String) -> Self
    {
        Self {
            client,
            q,
            fields: None,
            offset: None,
            count: None,
            city: None,
            hometown: None,
            sex: None,
            status: None,
            online: None,
            sort: None,
            polit_views: None,
            fav_music: None,
            fav_shows: None,
            fav_books: None,
        }
    }
    pub async fn send(self) -> Result<Vec<User>, ApiError> {
        ApiRequest::new(self.client, "users.search", self)
            .get()
            .send()
            .await
    }
}