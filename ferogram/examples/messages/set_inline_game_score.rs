// https://tgapis.github.io/x/ferogram/methods/messages/set_inline_game_score.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::SetInlineGameScore {
        edit_message: false,
        force: false,
        id: tl::enums::InputBotInlineMessageId::InputBotInlineMessageId(tl::types::InputBotInlineMessageId {
            dc_id: 42,
            id: 12345678,
            access_hash: 12345678,
        }),
        user_id: tl::enums::InputUser::UserSelf,
        score: 42,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
