// https://tgapis.github.io/x/ferogram/methods/stories/get_story_views_list.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::stories::GetStoryViewsList {
        just_contacts: false,
        reactions_first: false,
        forwards_first: false,
        peer: tl::enums::InputPeer::PeerSelf,
        q: None,
        id: 42,
        offset: "text".to_string(),
        limit: 42,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
