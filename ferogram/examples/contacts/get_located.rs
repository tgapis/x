// https://tgapis.github.io/x/ferogram/methods/contacts/get_located.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::contacts::GetLocated {
        background: false,
        geo_point: tl::enums::InputGeoPoint::InputGeoPoint(tl::types::InputGeoPoint {
            lat: 0.0,
            long: 0.0,
            accuracy_radius: None,
        }),
        self_expires: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
