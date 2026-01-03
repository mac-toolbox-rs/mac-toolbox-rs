# Mac Toolbox Test Servers

Simple Python test servers for validating OpenTransport networking examples in mac-toolbox-rs. These servers run on the host machine and communicate with examples running in the Mac OS 9 emulator (SheepShaver, QEMU, etc.).

## Prerequisites

- [uv](https://docs.astral.sh/uv/) - Fast Python package manager and runner

Install uv (if not already installed):

```bash
# macOS/Linux
curl -LsSf https://astral.sh/uv/install.sh | sh

# Or with Homebrew
brew install uv
```

## Quick Start

```bash
cd test-servers

# Run a single server (blocks terminal)
uv run tcp_echo.py

# Or run in background
uv run tcp_echo.py &
```

### Running Multiple Servers

For comprehensive testing, run the appropriate servers for your examples:

```bash
cd test-servers

# TCP examples (tcp_client, tcp_chat)
uv run tcp_echo.py &    # Port 8080
uv run tcp_repl.py &    # Port 8081

# UDP examples (udp_echo)
uv run udp_echo.py &    # Port 9000

# HTTP example (http_simple)
# Note: Uses port 8080 - stop tcp_echo first!
uv run http_simple.py &
```

### Managing Background Servers

```bash
# View running background jobs
jobs

# Bring a server to foreground
fg %1

# Kill specific server
kill %1

# Kill all Python servers
pkill -f "python.*_echo\|python.*_repl\|python.*http_simple"

# Or simply
killall python3
```

## Server Reference

| Server | Port | Protocol | Used By |
|--------|------|----------|---------|
| `tcp_echo.py` | 8080 | TCP echo | tcp_client.rs |
| `tcp_repl.py` | 8081 | TCP REPL | tcp_chat.rs |
| `udp_echo.py` | 9000 | UDP echo | udp_echo.rs |
| `http_simple.py` | 8080 | HTTP/1.0 | http_simple.rs |

**Port Conflict:** `tcp_echo.py` and `http_simple.py` both use port 8080. Run only one at a time.

## Network Configuration

The Mac OS 9 emulator typically exposes the host as **10.0.2.2**. This is the default for:
- SheepShaver (slirp networking)
- QEMU user-mode networking

All servers bind to `0.0.0.0` so they accept connections from any interface.

If your emulator uses a different host IP, update the address in the Rust examples:

```rust
// In examples, change this line:
let server_addr = SocketAddrV4::new(Ipv4Addr::new(10, 0, 2, 2), 8080);
```

## Server Details

### tcp_echo.py (Port 8080)

Echoes all received TCP data back to the client.

```bash
uv run tcp_echo.py
```

- Accepts TCP connections
- Echoes all received bytes immediately
- Logs connections and data transfers

### udp_echo.py (Port 9000)

Echoes UDP datagrams back to the sender.

```bash
uv run udp_echo.py
```

- Receives UDP datagrams
- Sends identical datagram back to sender
- Logs sender addresses and data

### http_simple.py (Port 8080)

Minimal HTTP/1.0 server returning a simple HTML page.

```bash
uv run http_simple.py
```

Response includes `Content-Length` header for parsing tests:

```
HTTP/1.0 200 OK
Content-Type: text/html; charset=utf-8
Content-Length: 234
Connection: close

<!DOCTYPE html>
...
```

### tcp_repl.py (Port 8081)

Interactive line-based TCP server for bidirectional testing.

```bash
uv run tcp_repl.py
```

Commands:
- `help` - Show available commands
- `status` - Show connection uptime
- `time` - Show current server time
- `echo <msg>` - Echo back message
- `quit` - Close connection (handled by client)
- Any other text is echoed back

Example session:
```
Server: Welcome to TCP REPL! Type 'help' for commands.
Client: hello
Server: Echo: hello
Client: time
Server: Server time: 2024-01-03 10:30:45
```

## Troubleshooting

### Connection Refused

1. **Check server is running:**
   ```bash
   lsof -i :8080  # or :9000, :8081
   ```

2. **Check firewall:** Ensure macOS allows incoming connections

3. **Verify network:** From emulator, ping 10.0.2.2 if network tools available

### Port Already in Use

```bash
# Find what's using the port
lsof -i :8080

# Kill the process
kill <PID>
```

### uv Not Found

```bash
# Check if uv is installed
which uv

# Install if missing
curl -LsSf https://astral.sh/uv/install.sh | sh

# Restart terminal or source shell config
source ~/.zshrc  # or ~/.bashrc
```

## How uv Works

These servers use only Python standard library, so `uv run` executes them directly without installing dependencies:

```bash
# uv automatically finds/downloads Python and runs the script
uv run tcp_echo.py

# Equivalent to (but faster and more reliable):
python3 tcp_echo.py
```

No virtual environment, no pip install, no setup required. Just `uv run <script>.py`.
