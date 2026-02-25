use claw_core::error::{ClawError, ClawResult};

/// Send a message to a Telegram chat via a Bot API URL.
/// The URL format is:
///   https://api.telegram.org/bot{TOKEN}/sendMessage?chat_id={CHAT_ID}
pub async fn send_telegram_message(api_url: &str, text: &str) -> ClawResult<()> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| ClawError::NetworkError(e.to_string()))?;

    let payload = serde_json::json!({ "text": text, "parse_mode": "HTML" });

    let resp = client
        .post(api_url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| ClawError::NetworkError(e.to_string()))?;

    if !resp.status().is_success() {
        return Err(ClawError::NetworkError(format!(
            "Telegram API returned HTTP {}",
            resp.status()
        )));
    }

    tracing::info!("Telegram notification sent");
    Ok(())
}