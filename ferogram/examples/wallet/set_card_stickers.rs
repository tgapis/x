// https://tgapis.github.io/x/ferogram/methods/wallet/set_card_stickers.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::wallet::SetCardStickers {
        stickers: vec![tl::enums::InputWalletCardSticker::InputWalletCardSticker(tl::types::InputWalletCardSticker {
            coordinates: tl::enums::MediaAreaCoordinates::MediaAreaCoordinates(tl::types::MediaAreaCoordinates {
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
                rotation: 0.0,
                radius: None,
            }),
            nft_address: "text".to_string(),
        })],
        bg_nft_address: None,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
