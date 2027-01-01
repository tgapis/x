// https://tgapis.github.io/x/ferogram/methods/auth/bind_temp_auth_key.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::auth::BindTempAuthKey {
        perm_auth_key_id: 12345678,
        nonce: 12345678,
        expires_at: 42,
        encrypted_message: b"data".to_vec(),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
