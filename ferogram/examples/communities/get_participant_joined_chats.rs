// https://tgapis.github.io/x/ferogram/methods/communities/get_participant_joined_chats.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::communities::GetParticipantJoinedChats {
        community: tl::enums::InputChannel::InputChannel(tl::types::InputChannel {
            channel_id: 12345678,
            access_hash: 12345678,
        }),
        participant: tl::enums::InputPeer::PeerSelf,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
