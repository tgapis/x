// https://tgapis.github.io/x/ferogram/methods/stories/send_story.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::stories::SendStory {
        pinned: false,
        noforwards: false,
        fwd_modified: false,
        peer: tl::enums::InputPeer::PeerSelf,
        media: tl::enums::InputMedia::Contact(tl::types::InputMediaContact {
            phone_number: "text".to_string(),
            first_name: "text".to_string(),
            last_name: "text".to_string(),
            vcard: "text".to_string(),
        }),
        media_areas: None,
        caption: None,
        entities: None,
        privacy_rules: vec![tl::enums::InputPrivacyRule::InputPrivacyValueAllowContacts],
        random_id: 12345678,
        period: None,
        fwd_from_id: None,
        fwd_from_story: None,
        albums: None,
        music: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
