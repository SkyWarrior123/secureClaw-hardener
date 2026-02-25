use std::path::Path;
use claw_core::error::ClawResult;

/// Write a cron job that runs `claw-harden update-check` daily at 09:00.
/// The cron output is appended to a log file in the install directory.
pub fn install_cron_job(install_dir: &Path) -> ClawResult<String> {
    let binary = std::env::current_exe()
        .unwrap_or_else(|_| std::path::PathBuf::from("claw-harden"));

    let log_file = install_dir.join("update-check.log");
    let cron_line = format!(
        "0 9 * * * {} update-check --json >> {} 2>&1",
        binary.display(),
        log_file.display()
    );

    tracing::info!("Suggested cron entry:\n  {}", cron_line);
    Ok(cron_line)
}

/// Write a systemd user timer unit for systems that use systemd.
/// Placed in ~/.config/systemd/user/ so no root access is needed.
pub fn install_systemd_timer(install_dir: &Path) -> ClawResult<()> {
    let home = dirs::home_dir()
        .ok_or_else(|| claw_core::error::ClawError::NotInstalled)?;
    let systemd_dir = home.join(".config").join("systemd").join("user");
    std::fs::create_dir_all(&systemd_dir)?;

    let binary = std::env::current_exe()
        .unwrap_or_else(|_| std::path::PathBuf::from("claw-harden"));

    let service = format!(
        "[Unit]\nDescription=claw-harden daily update check\n\n\
         [Service]\nType=oneshot\nExecStart={} update-check --json\n",
        binary.display()
    );

    let timer = "[Unit]\nDescription=Run claw-harden update check daily\n\n\
                 [Timer]\nOnCalendar=daily\nPersistent=true\n\n\
                 [Install]\nWantedBy=timers.target\n";

    std::fs::write(systemd_dir.join("claw-harden-update.service"), service)?;
    std::fs::write(systemd_dir.join("claw-harden-update.timer"), timer)?;

    tracing::info!("Systemd timer files written to {}", systemd_dir.display());
    Ok(())
}