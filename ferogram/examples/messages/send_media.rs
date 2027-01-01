// https://tgapis.github.io/x/ferogram/methods/messages/send_media.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::messages::SendMedia {
        silent: false,
        background: false,
        clear_draft: false,
        noforwards: false,
        update_stickersets_order: false,
        invert_media: false,
        allow_paid_floodskip: false,
        transcribed: false,
        peer: tl::enums::InputPeer::PeerSelf,
        reply_to: None,
        media: tl::enums::InputMedia::Contact(tl::types::InputMediaContact {
            phone_number: "text".to_string(),
            first_name: "text".to_string(),
            last_name: "text".to_string(),
            vcard: "text".to_string(),
        }),
        message: "text".to_string(),
        transcription_timestamps: None,
        random_id: 12345678,
        reply_markup: None,
        entities: None,
        schedule_date: None,
        schedule_repeat_period: None,
        send_as: None,
        quick_reply_shortcut: None,
        effect: None,
        allow_paid_stars: None,
        suggested_post: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
