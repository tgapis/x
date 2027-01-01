// https://tgapis.github.io/x/ferogram/methods/phone/accept_call.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::phone::AcceptCall {
        peer: tl::enums::InputPhoneCall::InputPhoneCall(tl::types::InputPhoneCall {
            id: 12345678,
            access_hash: 12345678,
        }),
        g_b: b"data".to_vec(),
        protocol: tl::enums::PhoneCallProtocol::PhoneCallProtocol(tl::types::PhoneCallProtocol {
            udp_p2p: false,
            udp_reflector: false,
            min_layer: 42,
            max_layer: 42,
            library_versions: vec!["text".to_string()],
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
