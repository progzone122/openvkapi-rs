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
        GetFollowersRequest::new(self.client, user_id)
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
    offset: Option<usize>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<usize>,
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
        self.offset = Some(offset);
        self
    }
    
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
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

    user_id: usize,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<usize>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<usize>,
}

impl<'a> GetFollowersRequest<'a> {
    pub fn new(client: &'a Client, user_id: usize) -> Self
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
        self.offset = Some(offset);
        self
    }
    
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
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
    offset: Option<usize>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<usize>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    city: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    hometown: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    sex: Option<Gender>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<MaterialStatus>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    online: Option<u8>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    sort: Option<Sort>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    polit_views: Option<PolitViews>,
    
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
    
    pub fn fields(mut self, fields: Vec<String>) -> Self {
        self.fields = Some(utils::csv(fields));
        self
    }
    
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }
    
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }
    
    pub fn city(mut self, city: String) -> Self {
        self.city = Some(city);
        self
    }
    
    pub fn hometown(mut self, hometown: String) -> Self {
        self.hometown = Some(hometown);
        self
    }
    
    pub fn sex(mut self, gender: Gender) -> Self {
        self.sex = Some(gender);
        self
    }
    
    pub fn marital_status(mut self, status: MaterialStatus) -> Self {
        self.status = Some(status);
        self
    }
    
    pub fn online(mut self, online: bool) -> Self {
        let online: u8 = online as u8;
        
        self.online = Some(online);
        self
    }
    
    pub fn sort(mut self, sort: Sort) -> Self {        
        self.sort = Some(sort);
        self
    }
    
    pub fn polit_views(mut self, polit: PolitViews) -> Self {
        self.polit_views = Some(polit);
        self
    }
    
    pub fn fav_music(mut self, music: impl Into<String>) -> Self {
        self.fav_music = Some(music.into());
        self
    }
    
    pub fn fav_shows(mut self, shows: impl Into<String>) -> Self {
        self.fav_shows = Some(shows.into());
        self
    }
    
    pub fn fav_books(mut self, books: impl Into<String>) -> Self {
        self.fav_books = Some(books.into());
        self
    }
    
    pub async fn send(self) -> Result<Vec<User>, ApiError> {
        ApiRequest::new(self.client, "users.search", self)
            .get()
            .send()
            .await
    }
}

#[derive(Debug, Copy, Clone, Serialize)]
#[repr(u8)]
pub enum Gender {
    Man = 0,
    Woman = 1,
    Other = 2
}

#[derive(Debug, Copy, Clone, Serialize)]
#[repr(u8)]
pub enum MaterialStatus {
    NotSelected = 1,
    Single = 2,
    InARelationship = 3,
    Engaged = 4,
    Married = 5,
    CivilUnion = 6,
    InLove = 7,
    Complicated = 8,
    ActivelySearching = 9
}

#[derive(Debug, Copy, Clone, Serialize)]
#[repr(u8)]
pub enum Sort {
    New = 0,
    Old = 1,
    Rating = 4
}

#[derive(Debug, Copy, Clone, Serialize)]
#[repr(u8)]
pub enum PolitViews {
    Indifferent = 1,
    Communist = 2,
    Socialist = 3,
    Moderate = 4,
    Liberal = 5,
    Conservative = 6,
    Monarchist = 7,
    UltraConservative = 8,
    Libertarian = 9
}