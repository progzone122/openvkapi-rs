pub mod auth;
pub mod groups;
pub mod newsfeed;
pub mod ovk;
pub mod user;
pub mod wall;

use serde::Deserialize;

use crate::error::ApiError;

#[derive(Deserialize, Debug)]
pub struct OpenVkResponse<T> {
    pub response: Option<T>,
    pub error: Option<OpenVkErrorDetail>,
}

#[derive(Deserialize, Debug)]
pub struct OpenVkErrorDetail {
    pub error_code: i32,
    pub error_msg: String,
}

#[derive(Debug)]
pub enum OpenVkResult<T> {
    Success(T),
    ApiError(OpenVkErrorDetail),
    InternalError(ApiError),
}
