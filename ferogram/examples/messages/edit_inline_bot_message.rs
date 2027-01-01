// https://tgapis.github.io/x/ferogram/methods/messages/edit_inline_bot_message.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::EditInlineBotMessage {
        no_webpage: false,
        invert_media: false,
        transcribed: false,
        id: tl::enums::InputBotInlineMessageId::InputBotInlineMessageId(tl::types::InputBotInlineMessageId {
            dc_id: 42,
            id: 12345678,
            access_hash: 12345678,
        }),
        message: None,
        transcription_timestamps: None,
        media: None,
        reply_markup: None,
        entities: None,
        rich_message: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
