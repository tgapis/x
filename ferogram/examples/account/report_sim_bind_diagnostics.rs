// https://tgapis.github.io/x/ferogram/methods/account/report_sim_bind_diagnostics.html

use ferogram::{Client, tl};

const API_ID: i32 = 12345; // from https://my.telegram.org
const API_HASH: &str = "your_api_hash";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Asks for a phone number or bot token on the first run.
    let (client, _shutdown) = Client::quick_connect("my.session", API_ID, API_HASH).await?;

    let request = tl::functions::account::ReportSimBindDiagnostics {
        events: vec![tl::enums::InputSimBindDiagnosticEvent::InputSimBindDiagnosticEvent(tl::types::InputSimBindDiagnosticEvent {
            sim_present: false,
            sim_changed: false,
            event_id: "text".to_string(),
            correlation_id: None,
            trigger: "text".to_string(),
            network: "text".to_string(),
            client_date: 42,
            subscriptions: None,
            active_subscription_count: None,
            background_seconds: None,
            check_duration_ms: None,
            reason: None,
            ui_event: None,
            local_bound_subscription_id: None,
            code_entry: None,
            retriever_result: None,
            retriever_error: None,
            cached_state_age_seconds: None,
            last_server_outcome: None,
            sim: None,
        })],
    };
    let result = client.invoke(&request).await?;
    println!("{result:#?}");
    Ok(())
}
