pub mod telegram;
pub mod webhook;

use claw_core::error::ClawResult;

/// Send a notification message via whatever channel is configured.
/// This is called by `claw-harden update-check` after discovering a new version.
pub async fn send_notification(webhook_url: &str, message: &str) -> ClawResult<()> {
    if webhook_url.is_empty() {
        tracing::debug!("No notification webhook configured — skipping");
        return Ok(());
    }

    if webhook_url.contains("api.telegram.org") {
        // Telegram bot API URL format
        telegram::send_telegram_message(webhook_url, message).await
    } else {
        // Generic webhook (Slack, Discord, WhatsApp Business)
        webhook::send_webhook(webhook_url, message).await
    }
}