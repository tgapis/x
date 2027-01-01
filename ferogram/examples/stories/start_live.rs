// https://tgapis.github.io/x/ferogram/methods/stories/start_live.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::stories::StartLive {
        pinned: false,
        noforwards: false,
        rtmp_stream: false,
        peer: tl::enums::InputPeer::PeerSelf,
        caption: None,
        entities: None,
        privacy_rules: vec![tl::enums::InputPrivacyRule::InputPrivacyValueAllowContacts],
        random_id: 12345678,
        messages_enabled: None,
        send_paid_messages_stars: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
