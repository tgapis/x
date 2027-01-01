// https://tgapis.github.io/x/ferogram/methods/feed/read_feed.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::feed::ReadFeed {
        filter_id: 42,
        max_position: tl::enums::FeedPosition::FeedPosition(tl::types::FeedPosition {
            date: 42,
            peer: tl::enums::Peer::User(tl::types::PeerUser {
                user_id: 12345678,
            }),
            id: 42,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
