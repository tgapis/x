// https://tgapis.github.io/x/ferogram/methods/help/save_app_log.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::help::SaveAppLog {
        events: vec![tl::enums::InputAppEvent::InputAppEvent(tl::types::InputAppEvent {
            time: 0.0,
            r#type: "text".to_string(),
            peer: 12345678,
            data: tl::enums::Jsonvalue::JsonNull,
        })],
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
