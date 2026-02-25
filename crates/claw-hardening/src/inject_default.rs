use std::path::Path;
use claw_core::error::ClawResult;

/// The secure default configs that claw-harden writes into an install directory.
/// These are embedded at compile time so the binary is self-contained —
/// no need to ship the defaults/ folder alongside the binary.

const DEFAULT_CLAWDBOT: &str = include_str!("../../../defaults/clawdbot.json");
const DEFAULT_TOOL_POLICY: &str = include_str!("../../../defaults/tool-policy.json");
const DEFAULT_INJECTION_POLICY: &str = include_str!("../../../defaults/injection-policy.json");
const DEFAULT_INSTANCE_POLICY: &str = include_str!("../../../defaults/instance-policy.json");

/// Write all secure default config files into the install directory.
/// Files are only written if they do not already exist (non-destructive).
/// Returns a list of (filename, action) pairs describing what happened.
pub fn write_secure_defaults(install_dir: &Path) -> ClawResult<Vec<(String, &'static str)>> {
    let mut actions = Vec::new();

    let files = [
        ("clawdbot.json", DEFAULT_CLAWDBOT),
        ("tool-policy.json", DEFAULT_TOOL_POLICY),
        ("injection-policy.json", DEFAULT_INJECTION_POLICY),
        ("instance-policy.json", DEFAULT_INSTANCE_POLICY),
    ];

    for (filename, content) in files {
        let dest = install_dir.join(filename);
        if dest.exists() {
            actions.push((filename.to_string(), "skipped (already exists)"));
            tracing::debug!("Skipping {filename} — already present");
        } else {
            std::fs::write(&dest, content)?;
            actions.push((filename.to_string(), "written"));
            tracing::info!("Written secure default: {filename}");
        }
    }

    Ok(actions)
}

/// Overwrite existing config files with secure defaults (force mode).
/// Used by `claw-harden fix` when the user explicitly requests it.
pub fn overwrite_secure_defaults(install_dir: &Path) -> ClawResult<Vec<String>> {
    let mut written = Vec::new();

    let files = [
        ("injection-policy.json", DEFAULT_INJECTION_POLICY),
        ("instance-policy.json", DEFAULT_INSTANCE_POLICY),
    ];

    // Only overwrite the supplementary files — never overwrite clawdbot.json
    // or tool-policy.json automatically as that would reset user customisations
    for (filename, content) in files {
        let dest = install_dir.join(filename);
        std::fs::write(&dest, content)?;
        written.push(filename.to_string());
        tracing::info!("Overwrote with secure defaults: {filename}");
    }

    Ok(written)
}