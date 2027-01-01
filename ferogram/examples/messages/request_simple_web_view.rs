// https://tgapis.github.io/x/ferogram/methods/messages/request_simple_web_view.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::RequestSimpleWebView {
        from_switch_webview: false,
        from_side_menu: false,
        compact: false,
        fullscreen: false,
        bot: tl::enums::InputUser::UserSelf,
        url: None,
        start_param: None,
        theme_params: None,
        platform: "text".to_string(),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
