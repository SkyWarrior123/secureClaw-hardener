use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct InjectionPolicy {
    #[serde(default)]
    pub email: EmailPolicy,
    #[serde(default)]
    pub web_fetch: WebFetchPolicy,
    #[serde(default)]
    pub memory: MemoryPolicy,
    #[serde(default)]
    pub exec: ExecPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmailPolicy {
    #[serde(default)]
    pub allow_unsafe_external_content: bool,
    #[serde(default = "bool_true")]
    pub strip_html_before_processing: bool,
    #[serde(default = "bool_true")]
    pub block_external_images: bool,
}

impl Default for EmailPolicy {
    fn default() -> Self {
        Self {
            allow_unsafe_external_content: false,
            strip_html_before_processing: true,
            block_external_images: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebFetchPolicy {
    #[serde(default = "bool_true")]
    pub sandbox_content: bool,
    #[serde(default = "default_max_content")]
    pub max_content_length: u64,
    #[serde(default = "bool_true")]
    pub block_script_tags: bool,
}

impl Default for WebFetchPolicy {
    fn default() -> Self {
        Self {
            sandbox_content: true,
            max_content_length: default_max_content(),
            block_script_tags: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryPolicy {
    #[serde(default = "bool_true")]
    pub require_confirmation_before_write: bool,
    #[serde(default = "bool_true")]
    pub log_all_writes: bool,
    #[serde(default = "bool_true")]
    pub flag_suspicious_patterns: bool,
}

impl Default for MemoryPolicy {
    fn default() -> Self {
        Self {
            require_confirmation_before_write: true,
            log_all_writes: true,
            flag_suspicious_patterns: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecPolicy {
    #[serde(default = "bool_true")]
    pub prompt_before_run: bool,
    #[serde(default)]
    pub allow_list_only: bool,
    #[serde(default)]
    pub allow_list: Vec<String>,
}

impl Default for ExecPolicy {
    fn default() -> Self {
        Self {
            prompt_before_run: true,
            allow_list_only: false,
            allow_list: vec![],
        }
    }
}

fn bool_true() -> bool { true }
fn default_max_content() -> u64 { 65536 }