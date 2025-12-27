use serde::Deserialize;

use crate::models::{groups, users};

// ovk.test
#[derive(Debug, Deserialize)]
pub struct TestResponse {
    pub authorized: bool,
    pub auth_with: String,
    pub version: String,
}

// ovk.aboutInstance
// https://docs.ovk.to/openvk_engine/api/methods/ovk/aboutInstance
#[derive(Debug, Deserialize)]
pub struct AboutInstanceResponse {
    pub statistics: Statistics,
    pub popular_groups: PopularGroups,
    pub administrators: Administrators,
    pub links: Links,
}

#[derive(Debug, Deserialize)]
pub struct Statistics {
    pub users_count: usize,
    pub online_users_count: usize,
    pub active_users_count: usize,
    pub groups_count: usize,
    pub wall_posts_count: usize,
}

#[derive(Debug, Deserialize)]
pub struct Administrators {
    pub count: usize,
    pub items: Vec<users::User>,
}

#[derive(Debug, Deserialize)]
pub struct PopularGroups {
    pub count: usize,
    pub items: Vec<groups::Group>,
}

#[derive(Debug, Deserialize)]
pub struct Links {
    pub count: usize,
    pub items: Vec<Link>,
}

#[derive(Debug, Deserialize)]
pub struct Link {
    pub name: String,
    pub url: String,
}
