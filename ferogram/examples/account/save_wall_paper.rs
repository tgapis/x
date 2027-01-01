// https://tgapis.github.io/x/ferogram/methods/account/save_wall_paper.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::SaveWallPaper {
        wallpaper: tl::enums::InputWallPaper::InputWallPaper(tl::types::InputWallPaper {
            id: 12345678,
            access_hash: 12345678,
        }),
        unsave: false,
        settings: tl::enums::WallPaperSettings::WallPaperSettings(tl::types::WallPaperSettings {
            blur: false,
            motion: false,
            background_color: None,
            second_background_color: None,
            third_background_color: None,
            fourth_background_color: None,
            intensity: None,
            rotation: None,
            emoticon: None,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
