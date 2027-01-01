// https://tgapis.github.io/x/ferogram/methods/payments/get_stars_transactions_by_id.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::payments::GetStarsTransactionsById {
        ton: false,
        peer: tl::enums::InputPeer::PeerSelf,
        id: vec![tl::enums::InputStarsTransaction::InputStarsTransaction(tl::types::InputStarsTransaction {
            refund: false,
            id: "text".to_string(),
        })],
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
