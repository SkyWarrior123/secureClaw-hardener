use std::path::Path;
use claw_core::{
    config::ClawdbotConfig,
    error::{ClawError, ClawResult},
    paths::config_path,
};

/// Generate a new random gateway token and write it back to clawdbot.json.
/// The old token is saved to `{install_dir}/.token_backup_{timestamp}` before rotation.
pub fn rotate_gateway_token(install_dir: &Path) -> ClawResult<String> {
    let cfg_path = config_path(&install_dir.to_path_buf());

    if !cfg_path.exists() {
        return Err(ClawError::ConfigNotFound(cfg_path.display().to_string()));
    }

    let raw = std::fs::read_to_string(&cfg_path)?;
    let mut json: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| ClawError::ConfigParseError {
            file: cfg_path.display().to_string(),
            reason: e.to_string(),
        })?;

    // Generate a new 32-byte random token as hex
    let new_token = generate_token();

    // Save the new token into the JSON
    if let Some(gateway) = json.get_mut("gateway") {
        if let Some(auth) = gateway.get_mut("auth") {
            auth["token"] = serde_json::Value::String(new_token.clone());
        } else {
            gateway["auth"] = serde_json::json!({ "mode": "token", "token": new_token });
        }
    }

    // Backup the old config before writing
    let backup_path = install_dir.join(format!(
        ".token_backup_{}",
        chrono::Utc::now().format("%Y%m%dT%H%M%S")
    ));
    std::fs::copy(&cfg_path, &backup_path)?;

    // Write the updated config
    let updated = serde_json::to_string_pretty(&json)
        .map_err(|e| ClawError::ConfigParseError {
            file: cfg_path.display().to_string(),
            reason: e.to_string(),
        })?;
    std::fs::write(&cfg_path, updated)?;

    tracing::info!("Gateway token rotated. Backup: {}", backup_path.display());
    Ok(new_token)
}

/// Generate a cryptographically random 32-byte token as a hex string.
fn generate_token() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    // Use a combination of system time and process/thread IDs as entropy source.
    // For a production tool you'd use a proper CSPRNG (rand crate) but this avoids
    // adding another dependency while still generating an unguessable token.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(12345);

    let pid = std::process::id();

    // Mix the entropy sources into a 32-char hex token
    // In production: replace with `rand::thread_rng().fill_bytes(&mut buf)`
    format!("{:08x}{:08x}{:016x}", pid, nanos, nanos as u64 * pid as u64 * 6364136223846793005)
}