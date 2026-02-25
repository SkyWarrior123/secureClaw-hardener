use claw_core::error::{ClawError, ClawResult};

/// Send a JSON webhook payload to a URL.
/// Works with Slack incoming webhooks, Discord webhooks, and any service
/// that accepts a `{"text": "..."}` or `{"content": "..."}` POST body.
pub async fn send_webhook(url: &str, message: &str) -> ClawResult<()> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| ClawError::NetworkError(e.to_string()))?;

    // Try both common webhook payload formats
    let payload = serde_json::json!({
        "text": message,       // Slack format
        "content": message,    // Discord format
    });

    let resp = client
        .post(url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| ClawError::NetworkError(e.to_string()))?;

    if !resp.status().is_success() {
        return Err(ClawError::NetworkError(format!(
            "Webhook returned HTTP {}",
            resp.status()
        )));
    }

    tracing::info!("Webhook notification sent to {}", url);
    Ok(())
}