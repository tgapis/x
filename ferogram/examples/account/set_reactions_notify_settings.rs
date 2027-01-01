// https://tgapis.github.io/x/ferogram/methods/account/set_reactions_notify_settings.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::SetReactionsNotifySettings {
        settings: tl::enums::ReactionsNotifySettings::ReactionsNotifySettings(tl::types::ReactionsNotifySettings {
            messages_notify_from: None,
            stories_notify_from: None,
            poll_votes_notify_from: None,
            sound: tl::enums::NotificationSound::Default,
            show_previews: false,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
