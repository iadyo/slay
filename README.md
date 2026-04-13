# slay

Tiny Rust utility for finding and stopping the process behind a TCP or UDP port.

## What it does

- finds a socket inode by port (TCP/TCP6/UDP/UDP6)
- resolves the owning process PID from `/proc`
- sends `SIGTERM` (default) or `SIGKILL` (`--force`)
- prints clean, colorized CLI output

## Quick run

```bash
cargo run -- --port 8080
```

Force kill:

```bash
cargo run -- --port 8080 --force
```

## Example flow

1. Resolve socket inode from the given port.
2. Resolve process PID from socket inode.
3. Terminate the process with `SIGTERM` or `SIGKILL`.

## Why this project

I built this as a practical Linux/Rust exercise: lightweight networking introspection + process management from a simple CLI.

## Notes

- Linux-only (`/proc` based)
- You may need elevated permissions to inspect or terminate some processes
