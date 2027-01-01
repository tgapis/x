// https://tgapis.github.io/x/ferogram/methods/messages/append_todo_list.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::AppendTodoList {
        peer: tl::enums::InputPeer::PeerSelf,
        msg_id: 42,
        list: vec![tl::enums::TodoItem::TodoItem(tl::types::TodoItem {
            id: 42,
            title: tl::enums::TextWithEntities::TextWithEntities(tl::types::TextWithEntities {
                text: "text".to_string(),
                entities: vec![tl::enums::MessageEntity::Unknown(tl::types::MessageEntityUnknown {
                    offset: 42,
                    length: 42,
                })],
            }),
        })],
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
