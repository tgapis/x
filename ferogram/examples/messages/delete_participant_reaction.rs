// https://tgapis.github.io/x/ferogram/methods/messages/delete_participant_reaction.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::DeleteParticipantReaction {
        peer: tl::enums::InputPeer::PeerSelf,
        msg_id: 42,
        participant: tl::enums::InputPeer::PeerSelf,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
