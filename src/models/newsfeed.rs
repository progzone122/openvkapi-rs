use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct NewsFeedGetResponse {
    pub items: Vec<Post>,
    pub next_from: usize
}

#[derive(Debug, Deserialize)]
pub struct Post {
    pub id: usize,
    pub from_id: isize,
    pub owner_id: isize,
    pub date: u16,
    pub post_type: String,
    pub text: String,
    pub copy_history: Vec<PostCopyHistory>,
    pub can_edit: bool,
    pub can_delete: bool,
    pub can_pin: bool,
    pub can_archive: bool,
    pub is_archived: bool,
    pub is_pinned: bool,
    pub is_explicit: bool,
    pub post_source: Vec<PostSource>,
    pub attachments: Vec<PostAttachments>,
    pub comments: Vec<PostComments>,
    pub likes: Vec<PostLikes>,
    pub reposts: Vec<PostReposts>
}

#[derive(Debug, Deserialize)]
pub struct PostCopyHistory {
    pub id: usize,
    pub from_id: isize,
    pub owner_id: isize,
    pub date: u16,
    pub post_type: String,
    pub text: String,
    pub attachments: Vec<PostAttachments>,
    pub post_source: Vec<PostSource>
}

#[derive(Debug, Deserialize)]
pub struct PostSource {
    #[serde(rename = "type")]
    pub type_: String
}

#[derive(Debug, Deserialize)]
pub struct PostAttachments {
    #[serde(rename = "type")]
    pub type_: String,
    
    #[serde(flatten)]
    pub photo: Option<Vec<PostAttachmentsPhoto>>
}

#[derive(Debug, Deserialize)]
pub struct PostAttachmentsPhoto {
    pub album_id: usize,
    pub date: u16,
    pub from_id: usize,
    pub owner_id: usize,
    pub sizes: Vec<PostAttachmentsPhotoSize>
}

#[derive(Debug, Deserialize)]
pub struct PostAttachmentsPhotoSize {
    pub url: String,
    pub width: Option<u8>,
    pub height: Option<u8>,
    pub crop: Option<u8>,
    #[serde(rename = "type")]
    pub type_: String
}

#[derive(Debug, Deserialize)]
pub struct PostComments {
    pub count: usize,
    pub can_post: usize,
}

#[derive(Debug, Deserialize)]
pub struct PostLikes {
    pub count: usize,
    pub user_likes: usize,
    pub can_like: usize,
    pub can_publish: usize,
}

#[derive(Debug, Deserialize)]
pub struct PostReposts {
    pub count: usize,
    pub user_reposted: usize
}