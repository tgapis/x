// https://tgapis.github.io/x/ferogram/methods/upload/get_file.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::upload::GetFile {
        precise: false,
        cdn_supported: false,
        location: tl::enums::InputFileLocation::InputFileLocation(tl::types::InputFileLocation {
            volume_id: 12345678,
            local_id: 42,
            secret: 12345678,
            file_reference: b"data".to_vec(),
        }),
        offset: 12345678,
        limit: 42,
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
