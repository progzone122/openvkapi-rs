use openvkapi::Client;
use openvkapi::methods::RequestBuilder;

#[tokio::main]
async fn main() {
    let client = Client::new("http://localhost:8080");

    let user = client
        .auth()
        .password_auth("example@gmail.com", "test")
        .send()
        .await
        .unwrap();

    if let Some(token) = user.access_token {
        println!("[INFO] Received access token: {}", token);
    } else {
        println!("[ERROR] The token was not received");
        println!("\nMore info:\n{:#?}", user);
    }
}
