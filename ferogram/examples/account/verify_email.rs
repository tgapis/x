// https://tgapis.github.io/x/ferogram/methods/account/verify_email.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::VerifyEmail {
        purpose: tl::enums::EmailVerifyPurpose::LoginSetup(tl::types::EmailVerifyPurposeLoginSetup {
            phone_number: "text".to_string(),
            phone_code_hash: "text".to_string(),
        }),
        verification: tl::enums::EmailVerification::Code(tl::types::EmailVerificationCode {
            code: "text".to_string(),
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
