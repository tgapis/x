// https://tgapis.github.io/x/ferogram/methods/messages/request_web_view.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::RequestWebView {
        from_bot_menu: false,
        silent: false,
        compact: false,
        fullscreen: false,
        peer: tl::enums::InputPeer::PeerSelf,
        bot: tl::enums::InputUser::UserSelf,
        url: None,
        start_param: None,
        theme_params: None,
        platform: "text".to_string(),
        reply_to: None,
        send_as: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
