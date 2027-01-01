// https://tgapis.github.io/x/ferogram/methods/messages/get_saved_dialogs.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::GetSavedDialogs {
        exclude_pinned: false,
        parent_peer: None,
        offset_date: 42,
        offset_id: 42,
        offset_peer: tl::enums::InputPeer::PeerSelf,
        limit: 42,
        hash: 12345678,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
