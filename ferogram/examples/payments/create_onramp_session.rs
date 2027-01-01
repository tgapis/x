// https://tgapis.github.io/x/ferogram/methods/payments/create_onramp_session.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::payments::CreateOnrampSession {
        provider: "text".to_string(),
        crypto_currency: "text".to_string(),
        address: "text".to_string(),
        payment_method: None,
        base_currency: None,
        base_amount: None,
        memo: None,
        theme: None,
        success_return_url: None,
        fail_return_url: None,
        crypto_amount: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
