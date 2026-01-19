use openvkapi::{Client, error::ApiError};

const ACCESS_TOKEN: &str =
    "3-826c8c9d-ba09b442-162e5dd7-f0ba49a6-063ffae1-8f19382f-9ae7680d-2582d640-61350ed0-jill";

#[tokio::main]
async fn main() {
    let mut client = Client::new("http://localhost:8080");

    client.set_token(ACCESS_TOKEN);

    let global_news = client.newsfeed().get_global().count(2).send().await;

    match global_news {
        Ok(res) => println!("[OK] Global news: {:#?}", res),
        Err(ApiError::OpenVk { code, message }) => eprintln!("[OVK ERROR ({})]: {}", code, message),
        Err(e) => eprintln!("[ERROR]: {:#?}", e),
    }
}
