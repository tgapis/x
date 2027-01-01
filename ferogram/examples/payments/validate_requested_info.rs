// https://tgapis.github.io/x/ferogram/methods/payments/validate_requested_info.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::payments::ValidateRequestedInfo {
        save: false,
        invoice: tl::enums::InputInvoice::Message(tl::types::InputInvoiceMessage {
            peer: tl::enums::InputPeer::PeerSelf,
            msg_id: 42,
        }),
        info: tl::enums::PaymentRequestedInfo::PaymentRequestedInfo(tl::types::PaymentRequestedInfo {
            name: None,
            phone: None,
            email: None,
            shipping_address: None,
        }),
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
