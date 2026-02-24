use openvkapi::{Client, error::ApiError};

mod config;
use config::{ACCESS_TOKEN, URL};

#[tokio::main]
async fn main() {
    let mut client = Client::new(URL);

    client.set_token(ACCESS_TOKEN);

    let ids = ["2_20"];

    let posts = client
        .wall()
        .get_by_id(ids)
        // .fields(vec!["sex".to_string()]) Эта хрень не реализована в апи, пока не трогайте
        .extended(true)
        .send()
        .await;

    match posts {
        Ok(res) => println!("[OK] Posts {:?} getById response:\n{:#?}", ids, res),
        Err(ApiError::OpenVk { code, message }) => eprintln!("[OVK ERROR ({})]: {}", code, message),
        Err(e) => eprintln!("[ERROR]: {:#?}", e),
    }
}
