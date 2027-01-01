// https://tgapis.github.io/x/ferogram/methods/invoke_with_messages_range.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::InvokeWithMessagesRange {
        range: tl::enums::MessageRange::MessageRange(tl::types::MessageRange {
            min_id: 42,
            max_id: 42,
        }),
        query: tl::functions::help::GetConfig {},
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
