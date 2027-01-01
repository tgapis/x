// https://tgapis.github.io/x/ferogram/methods/contacts/add_contact.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::contacts::AddContact {
        add_phone_privacy_exception: false,
        id: tl::enums::InputUser::UserSelf,
        first_name: "text".to_string(),
        last_name: "text".to_string(),
        phone: "text".to_string(),
        note: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
