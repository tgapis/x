// https://tgapis.github.io/x/ferogram/methods/messages/search_global.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::SearchGlobal {
        broadcasts_only: false,
        groups_only: false,
        users_only: false,
        folder_id: None,
        community: None,
        q: "text".to_string(),
        filter: tl::enums::MessagesFilter::InputMessagesFilterPhotos,
        min_date: 42,
        max_date: 42,
        offset_rate: 42,
        offset_peer: tl::enums::InputPeer::PeerSelf,
        offset_id: 42,
        limit: 42,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
