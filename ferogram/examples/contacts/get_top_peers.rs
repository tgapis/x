// https://tgapis.github.io/x/ferogram/methods/contacts/get_top_peers.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::contacts::GetTopPeers {
        correspondents: false,
        bots_pm: false,
        bots_inline: false,
        phone_calls: false,
        forward_users: false,
        forward_chats: false,
        groups: false,
        channels: false,
        bots_app: false,
        bots_guestchat: false,
        offset: 42,
        limit: 42,
        hash: 12345678,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
