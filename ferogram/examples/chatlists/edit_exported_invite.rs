// https://tgapis.github.io/x/ferogram/methods/chatlists/edit_exported_invite.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::chatlists::EditExportedInvite {
        chatlist: tl::enums::InputChatlist::DialogFilter(tl::types::InputChatlistDialogFilter {
            filter_id: 42,
        }),
        slug: "text".to_string(),
        title: None,
        peers: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
