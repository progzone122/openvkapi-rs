use serde::Serialize;

use crate::{Client, methods::ApiRequest, models::auth::AuthResponse};

/// Authorization
/// https://docs.ovk.to/openvk_engine/api/authorization
pub struct AuthMethods<'a> {
    client: &'a Client
}

impl<'a> AuthMethods<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }
    
    /// Password authorization
    /// 
    /// Example:
    /// client.auth().password_auth("example@gmail.com", "the_best_password_ever").send().await
    /// 
    pub fn password_auth(&'a self, username: impl Into<String>, password: impl Into<String>) -> ApiRequest<'a, PasswordAuthParams, AuthResponse> {
        ApiRequest::new(
            self.client, 
            "token",
            PasswordAuthParams {
                grant_type: String::from("password"),
                username: username.into(),
                password: password.into(),
                code: None
            }
        )
        .raw_path()
    }
    pub fn password_auth_with_2fa(&'a self, username: impl Into<String>, password: impl Into<String>, code: impl Into<String>) -> ApiRequest<'a, PasswordAuthParams, AuthResponse> {
        ApiRequest::new(
            self.client, 
            "token",
            PasswordAuthParams {
                grant_type: String::from("password"),
                username: username.into(),
                password: password.into(),
                code: Some(code.into())
            }
        )
        .raw_path()
    }
}

#[derive(Debug, Serialize)]
pub struct PasswordAuthParams {
    grant_type: String,
    username: String,
    password: String,
    code: Option<String>
}