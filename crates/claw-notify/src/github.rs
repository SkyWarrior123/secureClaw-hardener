use semver::Version;
use serde::Deserialize;
use claw_core::error::{ClawError, ClawResult};
use claw_core::version::parse_version;

const RELEASES_URL: &str =
    "https://api.github.com/repos/openclaw/openclaw/releases/latest";

#[derive(Debug, Deserialize)]
pub struct GitHubRelease {
    pub tag_name: String,
    pub name: String,
    pub body: Option<String>,
    pub published_at: String,
}

/// Everything the caller needs to know about an available update
#[derive(Debug)]
pub struct UpdateInfo {
    pub latest_version: Version,
    pub current_version: Version,
    pub update_available: bool,
    /// True if the release notes mention CVEs or "security" — escalate priority
    pub contains_security_fix: bool,
    pub release_notes: Option<String>,
    pub published_at: String,
}

impl UpdateInfo {
    pub fn summary(&self) -> String {
        if !self.update_available {
            return format!("Up to date ({})", self.current_version);
        }
        let security = if self.contains_security_fix {
            "SECURITY FIX INCLUDED"
        } else {
            ""
        };
        format!(
            "Update available: {} → {}{}",
            self.current_version, self.latest_version, security
        )
    }
}

/// Query the GitHub Releases API for the latest OpenClaw version.
/// Returns an `UpdateInfo` struct for the caller to decide what to do.
pub async fn check_for_updates(current_version: &str) -> ClawResult<UpdateInfo> {
    let client = reqwest::Client::builder()
        .user_agent("claw-harden/0.1 (github.com/pottertech/openclaw-secure-start)")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| ClawError::NetworkError(e.to_string()))?;

    let resp = client
        .get(RELEASES_URL)
        .send()
        .await
        .map_err(|e| ClawError::NetworkError(e.to_string()))?;

    if !resp.status().is_success() {
        return Err(ClawError::NetworkError(format!(
            "GitHub API returned HTTP {}",
            resp.status()
        )));
    }

    let release: GitHubRelease = resp
        .json()
        .await
        .map_err(|e| ClawError::NetworkError(e.to_string()))?;

    let latest = parse_version(&release.tag_name)?;
    let current = parse_version(current_version)?;

    let contains_security_fix = release
        .body
        .as_deref()
        .map(|body| {
            body.contains("CVE-")
                || body.to_lowercase().contains("security")
                || body.to_lowercase().contains("vulnerability")
        })
        .unwrap_or(false);

    Ok(UpdateInfo {
        update_available: latest > current,
        contains_security_fix,
        release_notes: release.body,
        published_at: release.published_at,
        latest_version: latest,
        current_version: current,
    })
}