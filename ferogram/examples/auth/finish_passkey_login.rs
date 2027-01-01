// https://tgapis.github.io/x/ferogram/methods/auth/finish_passkey_login.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::auth::FinishPasskeyLogin {
        credential: tl::enums::InputPasskeyCredential::PublicKey(tl::types::InputPasskeyCredentialPublicKey {
            id: "text".to_string(),
            raw_id: "text".to_string(),
            response: tl::enums::InputPasskeyResponse::Register(tl::types::InputPasskeyResponseRegister {
                client_data: tl::enums::DataJson::DataJson(tl::types::DataJson {
                    data: "text".to_string(),
                }),
                attestation_data: b"data".to_vec(),
            }),
        }),
        from_dc_id: None,
        from_auth_key_id: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
