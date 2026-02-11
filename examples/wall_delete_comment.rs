use openvkapi::{Client, error::ApiError, methods::RequestBuilder};

mod config;
use config::{ACCESS_TOKEN, URL};

#[tokio::main]
async fn main() {
    let mut client = Client::new(URL);

    client.set_token(ACCESS_TOKEN);

    let comment_id: usize = 8;

    let post = client.wall().delete_comment(comment_id).send().await;

    match post {
        Ok(res) => println!("[OK] Comment deleted:\n{:#?}", res),
        Err(ApiError::OpenVk { code, message }) => eprintln!("[OVK ERROR ({})]: {}", code, message),
        Err(e) => eprintln!("[ERROR]: {:#?}", e),
    }
}
