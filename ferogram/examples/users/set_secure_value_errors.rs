// https://tgapis.github.io/x/ferogram/methods/users/set_secure_value_errors.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::users::SetSecureValueErrors {
        id: tl::enums::InputUser::UserSelf,
        errors: vec![tl::enums::SecureValueError::Data(tl::types::SecureValueErrorData {
            r#type: tl::enums::SecureValueType::PersonalDetails,
            data_hash: b"data".to_vec(),
            field: "text".to_string(),
            text: "text".to_string(),
        })],
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
