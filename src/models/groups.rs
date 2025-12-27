use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Group {
    pub id: usize,
    pub name: String,
    pub screen_name: String,
    pub is_closed: bool,
    #[serde(rename = "type")]
    pub type_: String,
    pub is_member: usize,
    pub can_access_closed: bool,
}
