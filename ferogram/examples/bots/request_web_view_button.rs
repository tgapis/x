// https://tgapis.github.io/x/ferogram/methods/bots/request_web_view_button.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::bots::RequestWebViewButton {
        user_id: tl::enums::InputUser::UserSelf,
        button: tl::enums::KeyboardButton::KeyboardButton(tl::types::KeyboardButton {
            style: None,
            text: "text".to_string(),
            r#type: tl::enums::ButtonType::Default,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
