// https://tgapis.github.io/x/ferogram/methods/payments/update_star_gift_price.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::payments::UpdateStarGiftPrice {
        stargift: tl::enums::InputSavedStarGift::User(tl::types::InputSavedStarGiftUser {
            msg_id: 42,
        }),
        resell_amount: tl::enums::StarsAmount::StarsAmount(tl::types::StarsAmount {
            amount: 12345678,
            nanos: 42,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
