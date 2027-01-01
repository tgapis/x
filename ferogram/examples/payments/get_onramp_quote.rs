// https://tgapis.github.io/x/ferogram/methods/payments/get_onramp_quote.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::payments::GetOnrampQuote {
        provider: "text".to_string(),
        crypto_currency: "text".to_string(),
        base_currency: "text".to_string(),
        base_amount: None,
        crypto_amount: None,
        payment_method: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
