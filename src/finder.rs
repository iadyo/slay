use procfs::process::FDTarget;

pub fn lookup_connection(port: u16) -> Result<u64, String> {
    let tcp = procfs::net::tcp().map_err(|e| format!("Failed to read tcp: {}", e))?;
    if let Some(entry) = tcp
        .into_iter()
        .find(|entry| entry.local_address.port() == port)
    {
        return Ok(entry.inode);
    }

    let tcp6 = procfs::net::tcp6().map_err(|e| format!("Failed to read tcp6: {}", e))?;
    if let Some(entry) = tcp6
        .into_iter()
        .find(|entry| entry.local_address.port() == port)
    {
        return Ok(entry.inode);
    }

    let udp = procfs::net::udp().map_err(|e| format!("Failed to read udp: {}", e))?;
    if let Some(entry) = udp
        .into_iter()
        .find(|entry| entry.local_address.port() == port)
    {
        return Ok(entry.inode);
    }

    let udp6 = procfs::net::udp6().map_err(|e| format!("Failed to read udp6: {}", e))?;
    if let Some(entry) = udp6
        .into_iter()
        .find(|entry| entry.local_address.port() == port)
    {
        return Ok(entry.inode);
    }

    Err(format!("No TCP/UDP socket found for port: {}", port))
}

pub fn retrieve_process_pid_by_inode(inode: u64) -> Result<u64, String> {
    let processes = procfs::process::all_processes().map_err(|e| e.to_string())?;

    let found = processes.into_iter().find_map(|p| {
        let process = p.ok()?;
        let pid = process.pid;
        let fds = process.fd().ok()?;

        fds.into_iter().find_map(|fd| {
            let fd = fd.ok()?;
            match fd.target {
                FDTarget::Socket(socket_inode) if socket_inode == inode => Some(pid as u64),
                _ => None,
            }
        })
    });

    found.ok_or_else(|| format!("No process found for socket inode {}", inode))
}
