use serde::{Deserialize, Serialize};

/// Root structure — mirrors ~/.openclaw/clawdbot.json
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ClawdbotConfig {
    pub gateway: GatewayConfig,
    #[serde(default)]
    pub channel: ChannelConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GatewayConfig {
    #[serde(default = "default_bind")]
    pub bind: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default)]
    pub control_ui: ControlUiConfig,
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            bind: default_bind(),
            port: default_port(),
            auth: AuthConfig::default(),
            control_ui: ControlUiConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthConfig {
    #[serde(default = "default_auth_mode")]
    pub mode: String,
    #[serde(default = "default_token_rotation")]
    pub token_rotation_days: u32,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            mode: default_auth_mode(),
            token_rotation_days: default_token_rotation(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ControlUiConfig {
    #[serde(default = "bool_true")]
    pub enabled: bool,
    /// DANGEROUS: disables device identity checks entirely
    #[serde(default)]
    pub dangerously_disable_device_auth: bool,
    /// DANGEROUS: allows insecure auth flows
    #[serde(default)]
    pub allow_insecure_auth: bool,
    #[serde(default)]
    pub enforce_tailscale_serve: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChannelConfig {
    #[serde(default = "default_dm_policy")]
    pub dm_policy: String,
    #[serde(default)]
    pub allowlist: Vec<String>,
    #[serde(default = "default_group_policy")]
    pub group_policy: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoggingConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
    #[serde(default = "bool_true")]
    pub audit_log: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
            audit_log: true,
        }
    }
}

fn default_bind() -> String { "127.0.0.1".to_string() }
fn default_port() -> u16 { 18789 }
fn default_auth_mode() -> String { "token".to_string() }
fn default_token_rotation() -> u32 { 30 }
fn default_log_level() -> String { "info".to_string() }
fn default_dm_policy() -> String { "allowlist".to_string() }
fn default_group_policy() -> String { "closed".to_string() }
fn bool_true() -> bool { true }