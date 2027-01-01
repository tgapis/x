// https://tgapis.github.io/x/ferogram/methods/bots/set_bot_settings.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::bots::SetBotSettings {
        bot: None,
        inline_mode: None,
        inline_placeholder: None,
        inline_geo: None,
        inline_feedback: None,
        nochats: None,
        chat_history: None,
        business: None,
        can_manage_bots: None,
        guestchat: None,
        guard: None,
        forum_view: None,
        forum_can_manage_topics: None,
        forum_sidebar: None,
        bot_to_bot_communication_mode: None,
        callback_mode: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
