// https://tgapis.github.io/x/ferogram/methods/messages/accept_encryption.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::AcceptEncryption {
        peer: tl::enums::InputEncryptedChat::InputEncryptedChat(tl::types::InputEncryptedChat {
            chat_id: 42,
            access_hash: 12345678,
        }),
        g_b: b"data".to_vec(),
        key_fingerprint: 12345678,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
