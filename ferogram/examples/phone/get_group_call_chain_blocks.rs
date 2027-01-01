// https://tgapis.github.io/x/ferogram/methods/phone/get_group_call_chain_blocks.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::phone::GetGroupCallChainBlocks {
        call: tl::enums::InputGroupCall::InputGroupCall(tl::types::InputGroupCall {
            id: 12345678,
            access_hash: 12345678,
        }),
        sub_chain_id: 42,
        offset: 42,
        limit: 42,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
