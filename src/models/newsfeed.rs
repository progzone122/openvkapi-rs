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
    pub date: u32,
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
    pub post_source: PostSource,
    pub attachments: Vec<PostAttachment>,
    pub comments: PostComments,
    pub likes: PostLikes,
    pub reposts: PostReposts
}

#[derive(Debug, Deserialize)]
pub struct PostCopyHistory {
    pub id: usize,
    pub from_id: isize,
    pub owner_id: isize,
    pub date: u32,
    pub post_type: String,
    pub text: String,
    pub attachments: Vec<PostAttachment>,
    pub post_source: PostSource
}

#[derive(Debug, Deserialize)]
pub struct PostSource {
    #[serde(rename = "type")]
    pub type_: String
}

#[derive(Debug, Deserialize)]
pub struct PostAttachment {
    #[serde(rename = "type")]
    pub type_: String,
    
    #[serde(flatten)]
    pub photo: Option<PostAttachmentPhoto>
}

#[derive(Debug, Deserialize)]
pub struct PostAttachmentPhoto {
    pub album_id: usize,
    pub date: u32,
    pub from_id: isize,
    pub owner_id: isize,
    pub sizes: Vec<PostAttachmentPhotoSize>
}

#[derive(Debug, Deserialize)]
pub struct PostAttachmentPhotoSize {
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