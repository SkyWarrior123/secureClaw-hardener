use std::path::{Path, PathBuf};
use claw_core::{error::ClawResult, paths::find_all_install_dirs};

/// Result of a migration operation
pub struct MigrationResult {
    pub from: PathBuf,
    pub to: PathBuf,
    pub files_moved: usize,
    pub token_rotated: bool,
}

/// Migrate an old install directory (.clawdbot or .moltbot) to .openclaw.
/// If `rotate_tokens` is true, the gateway token is rotated after migration
/// (strongly recommended — any token that existed in an old install path
///  should be considered potentially compromised).
pub fn migrate_install_dir(
    from: &Path,
    rotate_tokens: bool,
) -> ClawResult<MigrationResult> {
    let home = dirs::home_dir()
        .ok_or_else(|| claw_core::error::ClawError::NotInstalled)?;
    let to = home.join(".openclaw");

    if to.exists() {
        tracing::warn!(
            "Target {} already exists — files will be merged, not replaced",
            to.display()
        );
    } else {
        std::fs::create_dir_all(&to)?;
    }

    let mut files_moved = 0;

    // Copy all files from old dir to new dir
    for entry in walkdir::WalkDir::new(from).into_iter().flatten() {
        let src = entry.path();
        let relative = src.strip_prefix(from).unwrap_or(src);
        let dst = to.join(relative);

        if src.is_dir() {
            std::fs::create_dir_all(&dst)?;
        } else {
            // Don't overwrite existing files in the destination
            if !dst.exists() {
                std::fs::copy(src, &dst)?;
                files_moved += 1;
            }
        }
    }

    tracing::info!(
        "Migrated {} file(s) from {} to {}",
        files_moved,
        from.display(),
        to.display()
    );

    // Rotate token if requested
    let token_rotated = if rotate_tokens && to.join("clawdbot.json").exists() {
        match crate::token_rotate::rotate_gateway_token(&to) {
            Ok(_) => {
                tracing::info!("Gateway token rotated after migration");
                true
            }
            Err(e) => {
                tracing::warn!("Could not rotate token during migration: {e}");
                false
            }
        }
    } else {
        false
    };

    Ok(MigrationResult {
        from: from.to_path_buf(),
        to,
        files_moved,
        token_rotated,
    })
}

/// Detect whether any old install directories exist alongside the current one.
/// Returns them so the user can be warned about orphaned credential stores.
pub fn find_orphaned_dirs() -> Vec<PathBuf> {
    let all = find_all_install_dirs();
    let home = dirs::home_dir().unwrap_or_default();
    let current = home.join(".openclaw");

    all.into_iter()
        .filter(|p| p != &current)
        .collect()
}