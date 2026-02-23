use serde::Deserialize;

use crate::models::{groups, newsfeed, user};

#[derive(Debug, Deserialize)]
pub struct WallGetResponse {
    pub items: Vec<newsfeed::Post>,
    pub count: usize,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub profiles: Option<Vec<user::User>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<groups::Group>>,
}

#[derive(Debug, Deserialize)]
pub struct WallGetByIdResponse {
    pub items: Vec<newsfeed::Post>,
}

#[derive(Debug, Deserialize)]
pub struct WallPostResponse {
    pub post_id: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateCommentResponse {
    pub comment_id: usize,
    pub parents_stack: Vec<()>, // Один хуй не используется в апи
}
