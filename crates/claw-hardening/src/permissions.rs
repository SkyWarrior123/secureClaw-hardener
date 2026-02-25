use std::path::Path;
use claw_core::error::{ClawError, ClawResult};
use walkdir::WalkDir;

/// Apply chmod 700 (rwx------) to a directory: only the owner can access it.
/// This is the primary defence against infostealer malware that crawls ~/.openclaw/.
pub fn secure_directory(path: &Path) -> ClawResult<()> {
    if !path.exists() {
        return Ok(());
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(path, perms).map_err(|e| ClawError::PermissionError {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;
        tracing::info!("chmod 700: {}", path.display());
    }

    #[cfg(windows)]
    {
        tracing::warn!(
            "Windows: Manual ACL restriction required for {}. \
             See docs/credential-encryption.md",
            path.display()
        );
    }

    Ok(())
}

/// Apply chmod 600 (rw-------) to every file inside a directory.
/// Returns a list of paths that were updated.
pub fn secure_files_in_dir(dir: &Path) -> ClawResult<Vec<String>> {
    let mut secured = Vec::new();

    for entry in WalkDir::new(dir).min_depth(1).into_iter().flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = std::fs::Permissions::from_mode(0o600);
            std::fs::set_permissions(path, perms).map_err(|e| ClawError::PermissionError {
                path: path.display().to_string(),
                reason: e.to_string(),
            })?;
        }

        secured.push(path.display().to_string());
    }

    Ok(secured)
}

/// Returns true if a directory currently has mode 700.
pub fn is_dir_secure(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .map(|m| m.permissions().mode() & 0o777 == 0o700)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        true
    }
}

/// Returns true if a file currently has mode 600.
pub fn is_file_secure(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.is_dir() { return true; }
        std::fs::metadata(path)
            .map(|m| m.permissions().mode() & 0o777 == 0o600)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        true
    }
}