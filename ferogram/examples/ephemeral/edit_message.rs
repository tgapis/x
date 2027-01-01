// https://tgapis.github.io/x/ferogram/methods/ephemeral/edit_message.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::ephemeral::EditMessage {
        invert_media: false,
        welcome: false,
        transcribed: false,
        peer: None,
        receiver_id: tl::enums::InputUser::UserSelf,
        id: 42,
        message: None,
        transcription_timestamps: None,
        media: None,
        entities: None,
        reply_markup: None,
        rich_message: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
