use serde::Deserialize;
use serde_repr::Deserialize_repr;
use serde_with::{serde_as, BoolFromInt};

/// User object
/// 
/// https://docs.ovk.to/openvk_engine/api/objects/user
#[serde_as]
#[derive(Deserialize, Debug)]
pub struct User {
    /// User id
    pub id: usize,
    /// User first name
    pub first_name: String,
    /// User last name
    pub last_name: String,
    /// Is user profile closed
    pub is_closed: bool,
    /// Can you see closed profile
    pub can_access_closed: bool,
    /// User is online?
    #[serde_as(as = "BoolFromInt")]
    pub online: bool,
    /// Gender: Other, Femele, Male
    pub sex: Option<Gender>,
    /// Does user has photo
    pub has_photo: Option<bool>,
    // Avatar photo urls
    pub photo_max_orig: Option<String>,
    pub photo_max: Option<String>,
    pub photo_50: Option<String>,
    pub photo_100: Option<String>,
    pub photo_200: Option<String>,
    /// Status. If user have audiostatus, returns status_audio
    pub status: Option<String>,
    /// Users shortcode
    pub screen_name: Option<String>,
    pub friend_status: Option<u8>,
    /// User last online
    pub last_seen: Option<u16>,
    /// Users favourite music
    pub music: Option<String>,
    /// Users favourite films
    pub movies: Option<String>,
    /// Users favourite tv shows
    pub tv: Option<String>,
    /// Users favourite books
    pub books: Option<String>,
    /// Users city
    pub city: Option<String>,
    /// Users interests
    pub interests: Option<String>,
    /// Users favourite quotes
    pub quotes: Option<String>,
    /// Users contact email
    pub email: Option<String>,
    /// Users telegram
    pub telegram: Option<String>,
    /// Users description
    pub about: Option<String>,
    /// Users rating
    pub rating: Option<u16>,
    /// Array with user's counters
    pub correct_counters: Option<UserCounters>,
    /// Background photo urls
    pub background: Option<Vec<String>>,
    /// User registration date
    pub reg_date: Option<u16>,
    /// Is user dead
    pub is_dead: Option<bool>,
    /// Nickname, or "middle name"
    pub nickname: Option<String>,
    /// Is blacklisted by current user
    pub blacklisted_by_me: Option<String>,
    /// Is this user blacklisted me
    pub blacklisted: Option<String>,
}

#[derive(Debug, Deserialize_repr)]
#[repr(u8)]
pub enum Gender {
    Other = 0,
    Female  = 1,
    Male    = 2,
}

#[derive(Deserialize, Debug)]
pub struct UserCounters {
    pub friends: u32,
    pub photos: u32,
    pub videos: u32,
    pub audios: u32,
    pub notes: u32,
    pub groups: u32,
    pub online_friends: u32
}