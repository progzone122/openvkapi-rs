use openvkapi::{Client, error::ApiError, methods::RequestBuilder};

mod config;
use config::{ACCESS_TOKEN, URL};

#[tokio::main]
async fn main() {
    let mut client = Client::new(URL);

    client.set_token(ACCESS_TOKEN);

    let user_id: usize = 2;

    // let post = client.wall().post(user_id, "test_message").send().await;

    let post2 = client.wall().delete(user_id, 8).send().await;

    match post2 {
        Ok(res) => println!("[OK] Post deleted:\n{:#?}", res),
        Err(ApiError::OpenVk { code, message }) => {
            eprintln!("[OVK ERROR ({})]: {}", code, message)
        }
        Err(e) => eprintln!("[ERROR]: {:#?}", e),
    }

    // match post {
    //     Ok(res) => {
    //         println!("[OK] Post created:\n{:#?}", res);

    //         let post2 = client.wall().delete(user_id, res.post_id).send().await;

    //         match post2 {
    //             Ok(res) => println!("[OK] Post deleted:\n{:#?}", res),
    //             Err(ApiError::OpenVk { code, message }) => {
    //                 eprintln!("[OVK ERROR ({})]: {}", code, message)
    //             }
    //             Err(e) => eprintln!("[ERROR]: {:#?}", e),
    //         }
    //     }
    //     Err(ApiError::OpenVk { code, message }) => eprintln!("[OVK ERROR ({})]: {}", code, message),
    //     Err(e) => eprintln!("[ERROR]: {:#?}", e),
    // }
}
