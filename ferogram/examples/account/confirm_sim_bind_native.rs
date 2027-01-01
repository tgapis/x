// https://tgapis.github.io/x/ferogram/methods/account/confirm_sim_bind_native.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::ConfirmSimBindNative {
        nonce: "text".to_string(),
        status: tl::enums::InputSimStatus::InputSimStatus(tl::types::InputSimStatus {
            fresh: false,
            ambiguous: false,
            permission_prompted: false,
            status: tl::enums::SimMatchStatus::Matched,
            trigger: "text".to_string(),
            seq: 12345678,
            check_date: 42,
            matched_subscription_id: None,
            slots: None,
            active_subscription_count: None,
            env: None,
            ios_auth_status: None,
            ios_hint: None,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
