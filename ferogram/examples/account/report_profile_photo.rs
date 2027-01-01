// https://tgapis.github.io/x/ferogram/methods/account/report_profile_photo.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::ReportProfilePhoto {
        peer: tl::enums::InputPeer::PeerSelf,
        photo_id: tl::enums::InputPhoto::InputPhoto(tl::types::InputPhoto {
            id: 12345678,
            access_hash: 12345678,
            file_reference: b"data".to_vec(),
        }),
        reason: tl::enums::ReportReason::InputReportReasonSpam,
        message: "text".to_string(),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
