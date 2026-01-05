pub mod auth;
pub mod groups;
pub mod ovk;
pub mod user;

use serde::Deserialize;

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
