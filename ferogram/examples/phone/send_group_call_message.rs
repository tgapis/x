// https://tgapis.github.io/x/ferogram/methods/phone/send_group_call_message.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::phone::SendGroupCallMessage {
        call: tl::enums::InputGroupCall::InputGroupCall(tl::types::InputGroupCall {
            id: 12345678,
            access_hash: 12345678,
        }),
        random_id: 12345678,
        message: tl::enums::TextWithEntities::TextWithEntities(tl::types::TextWithEntities {
            text: "text".to_string(),
            entities: vec![tl::enums::MessageEntity::Unknown(tl::types::MessageEntityUnknown {
                offset: 42,
                length: 42,
            })],
        }),
        allow_paid_stars: None,
        send_as: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
