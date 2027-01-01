// https://tgapis.github.io/x/ferogram/methods/messages/save_prepared_inline_message.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::SavePreparedInlineMessage {
        result: tl::enums::InputBotInlineResult::InputBotInlineResult(tl::types::InputBotInlineResult {
            id: "text".to_string(),
            r#type: "text".to_string(),
            title: None,
            description: None,
            url: None,
            thumb: None,
            content: None,
            send_message: tl::enums::InputBotInlineMessage::MediaAuto(tl::types::InputBotInlineMessageMediaAuto {
                invert_media: false,
                message: "text".to_string(),
                entities: None,
                reply_markup: None,
            }),
        }),
        user_id: tl::enums::InputUser::UserSelf,
        peer_types: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
