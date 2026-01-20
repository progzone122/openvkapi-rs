use openvkapi::{Client, error::ApiError};

mod config;
use config::{ACCESS_TOKEN, URL};

#[tokio::main]
async fn main() {
    let mut client = Client::new(URL);

    client.set_token(ACCESS_TOKEN);

    let user_id: usize = 2;

    let posts = client.wall().get(user_id).send().await;

    match posts {
        Ok(res) => println!("[OK] User {} posts:\n{:#?}", user_id, res),
        Err(ApiError::OpenVk { code, message }) => eprintln!("[OVK ERROR ({})]: {}", code, message),
        Err(e) => eprintln!("[ERROR]: {:#?}", e),
    }
}
