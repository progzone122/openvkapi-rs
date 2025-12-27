use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct User {
    pub id: usize,
    pub first_name: String,
    pub last_name: String,
    pub is_closed: bool,
    pub can_access_closed: bool,
    pub online: usize,
}
