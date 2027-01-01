// https://tgapis.github.io/x/ferogram/methods/messages/report_feed_events.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::ReportFeedEvents {
        events: vec![tl::enums::InputFeedEvent::InputFeedEvent(tl::types::InputFeedEvent {
            peer: tl::enums::InputPeer::PeerSelf,
            msg_id: 42,
            action: "text".to_string(),
            surface: "text".to_string(),
            recommendation_id: None,
            recommendation_rank: None,
            recommendation_role: None,
            kind: None,
            duration_ms: None,
            event_time: None,
            random_id: None,
        })],
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
