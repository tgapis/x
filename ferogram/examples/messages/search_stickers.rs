// https://tgapis.github.io/x/ferogram/methods/messages/search_stickers.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::SearchStickers {
        emojis: false,
        q: "text".to_string(),
        emoticon: "text".to_string(),
        lang_code: vec!["text".to_string()],
        offset: 42,
        limit: 42,
        hash: 12345678,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
