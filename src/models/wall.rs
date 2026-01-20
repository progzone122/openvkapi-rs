use serde::Deserialize;

use crate::models::{groups, newsfeed, user};

#[derive(Debug, Deserialize)]
pub struct WallGetResponse {
    pub items: Vec<newsfeed::Post>,
    pub count: usize,
    pub profiles: Vec<user::User>,
    pub groups: Vec<groups::Group>,
}
