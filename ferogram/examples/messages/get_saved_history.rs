// https://tgapis.github.io/x/ferogram/methods/messages/get_saved_history.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::GetSavedHistory {
        parent_peer: None,
        peer: tl::enums::InputPeer::PeerSelf,
        offset_id: 42,
        offset_date: 42,
        add_offset: 42,
        limit: 42,
        max_id: 42,
        min_id: 42,
        hash: 12345678,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
