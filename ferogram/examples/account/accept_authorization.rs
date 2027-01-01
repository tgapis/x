// https://tgapis.github.io/x/ferogram/methods/account/accept_authorization.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::AcceptAuthorization {
        bot_id: 12345678,
        scope: "text".to_string(),
        public_key: "text".to_string(),
        value_hashes: vec![tl::enums::SecureValueHash::SecureValueHash(tl::types::SecureValueHash {
            r#type: tl::enums::SecureValueType::PersonalDetails,
            hash: b"data".to_vec(),
        })],
        credentials: tl::enums::SecureCredentialsEncrypted::SecureCredentialsEncrypted(tl::types::SecureCredentialsEncrypted {
            data: b"data".to_vec(),
            hash: b"data".to_vec(),
            secret: b"data".to_vec(),
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
