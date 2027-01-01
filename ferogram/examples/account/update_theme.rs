// https://tgapis.github.io/x/ferogram/methods/account/update_theme.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::UpdateTheme {
        format: "text".to_string(),
        theme: tl::enums::InputTheme::InputTheme(tl::types::InputTheme {
            id: 12345678,
            access_hash: 12345678,
        }),
        slug: None,
        title: None,
        document: None,
        settings: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
