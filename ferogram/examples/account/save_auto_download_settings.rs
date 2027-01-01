// https://tgapis.github.io/x/ferogram/methods/account/save_auto_download_settings.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::SaveAutoDownloadSettings {
        low: false,
        high: false,
        settings: tl::enums::AutoDownloadSettings::AutoDownloadSettings(tl::types::AutoDownloadSettings {
            disabled: false,
            video_preload_large: false,
            audio_preload_next: false,
            phonecalls_less_data: false,
            stories_preload: false,
            photo_size_max: 42,
            video_size_max: 12345678,
            file_size_max: 12345678,
            video_upload_maxbitrate: 42,
            small_queue_active_operations_max: 42,
            large_queue_active_operations_max: 42,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
