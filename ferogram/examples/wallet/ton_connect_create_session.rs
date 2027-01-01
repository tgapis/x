// https://tgapis.github.io/x/ferogram/methods/wallet/ton_connect_create_session.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::wallet::TonConnectCreateSession {
        dapp_client_id: "text".to_string(),
        manifest_url: "text".to_string(),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
