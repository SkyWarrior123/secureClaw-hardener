use thiserror::Error;

#[debug(Debug, Error)]
pub enum ClawError {
    #[error("OpenClaw is not installed")]
    NotInstalled,

    #[error("Config file not found: {0}")]
    ConfigNotFound(String),

    #[error("Failed to parse config file '{file}': '{reason}'")]
    ConfigParseError {file: String, reason: String},

    #[error("Installed version is {installed} below the minimum safe version {minimum}")]
    UnsafeVersion { installed: String, minimum: String },

    #[error("Permission error on {path}: {reason}")]
    PermissionError { path: String, reason: String },

    #[error("Encryption Error: {0}")]
    EncryptionError(String),

    #[error("Network Error: {0}")]
    NetworkError(String),

    #[error("Version parse error: {0}")]
    VersionParse(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::error)
}

pub type ClawResult<T> = Result<T, ClawError>;