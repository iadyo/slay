use clap::Parser;
use owo_colors::OwoColorize;

use crate::cli::Args;

mod cli;
mod finder;
mod killer;

fn main() {
    let args = Args::parse();
    if let Err(err_msg) = run(args.port, args.force) {
        error(err_msg);
    }
}

fn run(port: u16, force: bool) -> Result<(), String> {
    if force {
        warn("Force mode enabled: process will be killed with SIGKILL.".to_string());
    }

    info(format!(
        "Searching active TCP/UDP sockets for port {}...",
        port
    ));

    let inode = finder::lookup_connection(port)?;
    ok(format!("Found socket inode {} for port {}.", inode, port));

    info("Resolving owning process...".to_string());
    let pid = finder::retrieve_process_pid_by_inode(inode)?;
    ok(format!("Found owning process PID: {}", pid));

    let signal_name = if force { "SIGKILL" } else { "SIGTERM" };
    info(format!("Sending {} to PID {}...", signal_name, pid));

    killer::kill_process(pid, force)?;
    ok(format!("Process {} terminated successfully.", pid));

    Ok(())
}

fn info(message: String) {
    println!("{} {}", "[INFO]".cyan().bold(), message);
}

fn ok(message: String) {
    println!("{} {}", "[OK]".green().bold(), message);
}

fn warn(message: String) {
    println!("{} {}", "[WARN]".yellow().bold(), message);
}

fn error(message: String) {
    println!("{} {}", "[ERR]".red().bold(), message);
}
