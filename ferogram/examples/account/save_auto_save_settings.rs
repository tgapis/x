// https://tgapis.github.io/x/ferogram/methods/account/save_auto_save_settings.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::SaveAutoSaveSettings {
        users: false,
        chats: false,
        broadcasts: false,
        peer: None,
        settings: tl::enums::AutoSaveSettings::AutoSaveSettings(tl::types::AutoSaveSettings {
            photos: false,
            videos: false,
            video_max_size: None,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
