// https://tgapis.github.io/x/ferogram/methods/payments/send_payment_form.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::payments::SendPaymentForm {
        form_id: 12345678,
        invoice: tl::enums::InputInvoice::Message(tl::types::InputInvoiceMessage {
            peer: tl::enums::InputPeer::PeerSelf,
            msg_id: 42,
        }),
        requested_info_id: None,
        shipping_option_id: None,
        credentials: tl::enums::InputPaymentCredentials::Saved(tl::types::InputPaymentCredentialsSaved {
            id: "text".to_string(),
            tmp_password: b"data".to_vec(),
        }),
        tip_amount: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
