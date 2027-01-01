// https://tgapis.github.io/x/ferogram/methods/bots/set_bot_commands.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::bots::SetBotCommands {
        scope: tl::enums::BotCommandScope::Default,
        lang_code: "text".to_string(),
        commands: vec![tl::enums::BotCommand::BotCommand(tl::types::BotCommand {
            ephemeral: false,
            command: "text".to_string(),
            description: "text".to_string(),
        })],
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
