use openvkapi::{Client, error::ApiError};

mod config;
use config::{ACCESS_TOKEN, URL};

#[tokio::main]
async fn main() {
    let mut client = Client::new(URL);

    client.set_token(ACCESS_TOKEN);

    let post_id: &str = "2_20";

    let posts = client.wall().get_by_id(post_id).send().await;

    match posts {
        Ok(res) => println!("[OK] Post {} getById response:\n{:#?}", post_id, res),
        Err(ApiError::OpenVk { code, message }) => eprintln!("[OVK ERROR ({})]: {}", code, message),
        Err(e) => eprintln!("[ERROR]: {:#?}", e),
    }
}
