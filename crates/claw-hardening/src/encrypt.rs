use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use age::secrecy::Secret;
use claw_core::error::{ClawError, ClawResult};
use walkdir::WalkDir;

/// Encrypt every file in the credentials directory using age with a passphrase.
/// Each file gets a `.age` extension. The original is zeroed and deleted.
/// Returns a list of paths that were encrypted.
pub fn encrypt_credentials_dir(
    credentials_dir: &Path,
    passphrase: &str,
) -> ClawResult<Vec<PathBuf>> {
    if !credentials_dir.exists() {
        return Ok(vec![]);
    }

    let mut encrypted = Vec::new();

    let entries: Vec<PathBuf> = WalkDir::new(credentials_dir)
        .min_depth(1)
        .into_iter()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|x| x.to_str())
                .map(|x| x != "age")
                .unwrap_or(true)
        })
        .map(|e| e.path().to_path_buf())
        .collect();

    for path in entries {
        let plaintext = std::fs::read(&path)
            .map_err(|e| ClawError::PermissionError {
                path: path.display().to_string(),
                reason: e.to_string(),
            })?;

        let ciphertext = encrypt_bytes(&plaintext, passphrase)?;

        // Build .age output path
        let enc_path = {
            let mut p = path.clone();
            let new_ext = match p.extension().and_then(|e| e.to_str()) {
                Some(ext) => format!("{ext}.age"),
                None => "age".to_string(),
            };
            p.set_extension(new_ext);
            p
        };

        std::fs::write(&enc_path, &ciphertext)
            .map_err(|e| ClawError::PermissionError {
                path: enc_path.display().to_string(),
                reason: e.to_string(),
            })?;

        // Securely overwrite the original with zeros before deleting
        secure_delete(&path)?;
        encrypted.push(enc_path);
    }

    Ok(encrypted)
}

/// Encrypt a byte slice with a passphrase using age, return ciphertext.
fn encrypt_bytes(plaintext: &[u8], passphrase: &str) -> ClawResult<Vec<u8>> {
    let encryptor = age::Encryptor::with_user_passphrase(Secret::new(passphrase.to_string()));

    let mut ciphertext = Vec::new();
    let mut writer = encryptor
        .wrap_output(&mut ciphertext)
        .map_err(|e| ClawError::EncryptionError(e.to_string()))?;

    writer
        .write_all(plaintext)
        .map_err(|e| ClawError::EncryptionError(e.to_string()))?;

    writer
        .finish()
        .map_err(|e| ClawError::EncryptionError(e.to_string()))?;

    Ok(ciphertext)
}

/// Decrypt a single `.age` file back to plaintext.
pub fn decrypt_file(enc_path: &Path, passphrase: &str) -> ClawResult<Vec<u8>> {
    let ciphertext = std::fs::read(enc_path)
        .map_err(|e| ClawError::PermissionError {
            path: enc_path.display().to_string(),
            reason: e.to_string(),
        })?;

    let decryptor = match age::Decryptor::new(ciphertext.as_slice())
        .map_err(|e| ClawError::EncryptionError(e.to_string()))?
    {
        age::Decryptor::Passphrase(d) => d,
        _ => return Err(ClawError::EncryptionError("Expected passphrase-encrypted file".into())),
    };

    let mut plaintext = Vec::new();
    let mut reader = decryptor
        .decrypt(&Secret::new(passphrase.to_string()), None)
        .map_err(|e| ClawError::EncryptionError(e.to_string()))?;

    reader
        .read_to_end(&mut plaintext)
        .map_err(|e| ClawError::EncryptionError(e.to_string()))?;

    Ok(plaintext)
}

/// Overwrite a file with zeros before deleting it to prevent trivial recovery.
fn secure_delete(path: &Path) -> ClawResult<()> {
    let len = std::fs::metadata(path)?.len() as usize;
    let zeros = vec![0u8; len];
    std::fs::write(path, &zeros)?;
    std::fs::remove_file(path)?;
    Ok(())
}