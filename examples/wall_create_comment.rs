use openvkapi::{Client, error::ApiError};

mod config;
use config::{ACCESS_TOKEN, URL};

#[tokio::main]
async fn main() {
    let mut client = Client::new(URL);

    client.set_token(ACCESS_TOKEN);

    let user_id: usize = 2;
    let post_id: usize = 20;

    let post = client
        .wall()
        .create_comment(user_id, post_id)
        .message("Hello world from openvkapi-rs!")
        .attachments(vec!["photo2_1"])
        .send()
        .await;

    match post {
        Ok(res) => println!("[OK] Post created:\n{:#?}", res),
        Err(ApiError::OpenVk { code, message }) => eprintln!("[OVK ERROR ({})]: {}", code, message),
        Err(e) => eprintln!("[ERROR]: {:#?}", e),
    }
}
