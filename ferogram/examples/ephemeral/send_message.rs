// https://tgapis.github.io/x/ferogram/methods/ephemeral/send_message.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::ephemeral::SendMessage {
        invert_media: false,
        welcome: false,
        anchor: false,
        noforwards: false,
        transcribed: false,
        peer: None,
        receiver_id: tl::enums::InputUser::UserSelf,
        query_id: None,
        message: "text".to_string(),
        transcription_timestamps: None,
        entities: None,
        media: None,
        reply_markup: None,
        rich_message: None,
        random_id: 12345678,
        reply_to: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
