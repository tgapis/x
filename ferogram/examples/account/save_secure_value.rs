// https://tgapis.github.io/x/ferogram/methods/account/save_secure_value.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::SaveSecureValue {
        value: tl::enums::InputSecureValue::InputSecureValue(tl::types::InputSecureValue {
            r#type: tl::enums::SecureValueType::PersonalDetails,
            data: None,
            front_side: None,
            reverse_side: None,
            selfie: None,
            translation: None,
            files: None,
            plain_data: None,
        }),
        secure_secret_id: 12345678,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
