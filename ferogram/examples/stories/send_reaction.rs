// https://tgapis.github.io/x/ferogram/methods/stories/send_reaction.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::stories::SendReaction {
        add_to_recent: false,
        peer: tl::enums::InputPeer::PeerSelf,
        story_id: 42,
        reaction: tl::enums::Reaction::Emoji(tl::types::ReactionEmoji {
            emoticon: "text".to_string(),
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
