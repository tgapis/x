// https://tgapis.github.io/x/ferogram/methods/users/get_saved_music.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::users::GetSavedMusic {
        id: tl::enums::InputUser::UserSelf,
        offset: 42,
        limit: 42,
        hash: 12345678,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
