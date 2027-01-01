// https://tgapis.github.io/x/ferogram/methods/init_connection.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::InitConnection {
        api_id: 42,
        device_model: "text".to_string(),
        system_version: "text".to_string(),
        app_version: "text".to_string(),
        system_lang_code: "text".to_string(),
        lang_pack: "text".to_string(),
        lang_code: "text".to_string(),
        proxy: None,
        params: None,
        query: tl::functions::help::GetConfig {},
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
