// https://tgapis.github.io/x/ferogram/methods/channels/update_emoji_status.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::channels::UpdateEmojiStatus {
        channel: tl::enums::InputChannel::InputChannel(tl::types::InputChannel {
            channel_id: 12345678,
            access_hash: 12345678,
        }),
        emoji_status: tl::enums::EmojiStatus::EmojiStatus(tl::types::EmojiStatus {
            document_id: 12345678,
            until: None,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
