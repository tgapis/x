// https://tgapis.github.io/x/ferogram/methods/payments/get_resale_star_gifts_merged.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::payments::GetResaleStarGiftsMerged {
        sort_by_price: false,
        sort_by_num: false,
        sort_desc: false,
        stars_only: false,
        ton_only: false,
        attributes_hash: None,
        gift_ids: vec![12345678],
        attributes: None,
        query: None,
        offset: "text".to_string(),
        limit: 42,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
