// https://tgapis.github.io/x/ferogram/methods/messages/get_unread_reactions.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::GetUnreadReactions {
        peer: tl::enums::InputPeer::PeerSelf,
        top_msg_id: None,
        saved_peer_id: None,
        offset_id: 42,
        add_offset: 42,
        limit: 42,
        max_id: 42,
        min_id: 42,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
