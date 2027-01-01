// https://tgapis.github.io/x/ferogram/methods/account/update_connected_bot.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::UpdateConnectedBot {
        deleted: false,
        rights: None,
        bot: tl::enums::InputUser::UserSelf,
        recipients: tl::enums::InputBusinessBotRecipients::InputBusinessBotRecipients(tl::types::InputBusinessBotRecipients {
            existing_chats: false,
            new_chats: false,
            contacts: false,
            non_contacts: false,
            exclude_selected: false,
            users: None,
            exclude_users: None,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
