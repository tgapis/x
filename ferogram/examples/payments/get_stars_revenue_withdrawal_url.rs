// https://tgapis.github.io/x/ferogram/methods/payments/get_stars_revenue_withdrawal_url.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::payments::GetStarsRevenueWithdrawalUrl {
        ton: false,
        peer: tl::enums::InputPeer::PeerSelf,
        amount: None,
        password: tl::enums::InputCheckPasswordSrp::InputCheckPasswordSrp(tl::types::InputCheckPasswordSrp {
            srp_id: 12345678,
            a: b"data".to_vec(),
            m1: b"data".to_vec(),
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
