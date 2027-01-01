// https://tgapis.github.io/x/ferogram/methods/messages/send_bot_requested_peer.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::SendBotRequestedPeer {
        peer: tl::enums::InputPeer::PeerSelf,
        msg_id: None,
        webapp_req_id: None,
        button_id: 42,
        requested_peers: vec![tl::enums::InputPeer::PeerSelf],
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
