// https://tgapis.github.io/x/ferogram/methods/upload/get_web_file.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::upload::GetWebFile {
        location: tl::enums::InputWebFileLocation::InputWebFileLocation(tl::types::InputWebFileLocation {
            url: "text".to_string(),
            access_hash: 12345678,
        }),
        offset: 42,
        limit: 42,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
