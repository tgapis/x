// https://tgapis.github.io/x/ferogram/methods/channels/edit_location.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::channels::EditLocation {
        channel: tl::enums::InputChannel::InputChannel(tl::types::InputChannel {
            channel_id: 12345678,
            access_hash: 12345678,
        }),
        geo_point: tl::enums::InputGeoPoint::InputGeoPoint(tl::types::InputGeoPoint {
            lat: 0.0,
            long: 0.0,
            accuracy_radius: None,
        }),
        address: "text".to_string(),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
