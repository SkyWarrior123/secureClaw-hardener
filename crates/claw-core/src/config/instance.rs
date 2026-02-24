use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct InstancePolicy {
    #[serde(default)]
    pub health: HealthPolicy,
    #[serde(default)]
    pub tokens: TokenPolicy,
    #[serde(default)]
    pub notifications: NotificationPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthPolicy {
    #[serde(default = "default_max_uptime")]
    pub max_uptime_days_without_audit: u32,
    #[serde(default = "default_abandoned_days")]
    pub warn_on_abandoned_instance_days: u32,
}

impl Default for HealthPolicy {
    fn default() -> Self {
        Self {
            max_uptime_days_without_audit: default_max_uptime(),
            warn_on_abandoned_instance_days: default_abandoned_days(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenPolicy {
    #[serde(default = "default_token_revoke")]
    pub auto_revoke_after_days: u32,
    #[serde(default)]
    pub rotate_on_startup: bool,
}

impl Default for TokenPolicy {
    fn default() -> Self {
        Self {
            auto_revoke_after_days: default_token_revoke(),
            rotate_on_startup: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NotificationPolicy {
    #[serde(default = "bool_true")]
    pub notify_on_new_tool_grant: bool,
    #[serde(default = "bool_true")]
    pub notify_on_auth_failure: bool,
    #[serde(default)]
    pub notify_channel_webhook: String,
}

fn default_max_uptime() -> u32 { 7 }
fn default_abandoned_days() -> u32 { 30 }
fn default_token_revoke() -> u32 { 30 }
fn bool_true() -> bool { true }