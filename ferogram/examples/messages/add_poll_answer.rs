// https://tgapis.github.io/x/ferogram/methods/messages/add_poll_answer.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::AddPollAnswer {
        peer: tl::enums::InputPeer::PeerSelf,
        msg_id: 42,
        answer: tl::enums::PollAnswer::PollAnswer(tl::types::PollAnswer {
            text: tl::enums::TextWithEntities::TextWithEntities(tl::types::TextWithEntities {
                text: "text".to_string(),
                entities: vec![tl::enums::MessageEntity::Unknown(tl::types::MessageEntityUnknown {
                    offset: 42,
                    length: 42,
                })],
            }),
            option: b"data".to_vec(),
            media: None,
            added_by: None,
            date: None,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
