// https://tgapis.github.io/x/ferogram/methods/messages/report_read_metrics.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::ReportReadMetrics {
        peer: tl::enums::InputPeer::PeerSelf,
        metrics: vec![tl::enums::InputMessageReadMetric::InputMessageReadMetric(tl::types::InputMessageReadMetric {
            msg_id: 42,
            view_id: 12345678,
            time_in_view_ms: 42,
            active_time_in_view_ms: 42,
            height_to_viewport_ratio_permille: 42,
            seen_range_ratio_permille: 42,
            recommendation_id: None,
            recommendation_rank: None,
            recommendation_role: None,
            surface: None,
            event_time: None,
        })],
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
