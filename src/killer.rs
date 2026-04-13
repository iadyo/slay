use std::process::Command;

pub fn kill_process(pid: u64, force: bool) -> Result<(), String> {
    let signal = if force { "-KILL" } else { "-TERM" };

    let status = Command::new("kill")
        .arg(signal)
        .arg(pid.to_string())
        .status()
        .map_err(|e| format!("Failed to execute kill command: {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "Kill command failed for PID {} with signal {}",
            pid, signal
        ))
    }
}
