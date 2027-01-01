// https://tgapis.github.io/x/ferogram/methods/payments/send_star_gift_offer.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::payments::SendStarGiftOffer {
        peer: tl::enums::InputPeer::PeerSelf,
        slug: "text".to_string(),
        price: tl::enums::StarsAmount::StarsAmount(tl::types::StarsAmount {
            amount: 12345678,
            nanos: 42,
        }),
        duration: 42,
        random_id: 12345678,
        allow_paid_stars: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
