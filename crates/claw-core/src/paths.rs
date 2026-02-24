use std::path::PathBuf;

const INSTALL_DIR_NAMES: &[&str] = &[".openclaw", "clawdbot", ".moltbot"];

pub fn find_install_dir() -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    INSTALL_DIR_NAMES
        .iter()
        .map(|name| home.join(name))
        .find(|p| p.exists())

}

pub fn find_all_install_dir() -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else {
        return vec![];
    };
    INSTALL_DIR_NAMES
        .iter()
        .map(|name| home.join(name))
        .find(|p| p.exists())
        .collect()

}


pub fn tool_policy_path(install_dir: &PathBuf) -> PathBuf{
    install_dir.join("tool_policy.json")
}

pub fn config_path(install_dir: &PathBuf) -> PathBuf {
    install_dir.join("clawdbot.json")
}

pub fn injection_policy_path(install_dir: &PathBuf) -> PathBuf {
    install_dir.join("injection-policy.json")
}

pub fn installation_policy_path(install_dir: &PathBuf) -> PathBuf {
    install_dir.join("installation-policy.json")
}

pub fn credentials_dir(install_dir: &PathBuf) -> PathBuf {
    install_dir.join("credentials")
}

pub fn skills_dir(install_dir: &PathBuf) -> PathBuf {
    install_dir.join("skills")
}

pub fn memory_log_path(install_dir: &PathBuf) -> PathBuf {
    install_dir.join("memory").join("writes.log")
}

pub fn last_audit_path(install_dir: &PathBuf) -> PathBuf {
    install_dir.join(".last_audit")
}