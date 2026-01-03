#!/usr/bin/env python3
"""
TCP Echo Server for testing mac-toolbox-rs networking examples.

Listens on port 8080 and echoes back all received data.
Run with: uv run tcp_echo.py
"""

import socket
import sys
from datetime import datetime


def log(msg: str) -> None:
    """Print timestamped log message."""
    timestamp = datetime.now().strftime("%H:%M:%S")
    print(f"[{timestamp}] {msg}", flush=True)


def main() -> None:
    """Run the TCP echo server."""
    host = "0.0.0.0"
    port = 8080

    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as server:
        server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        server.bind((host, port))
        server.listen(5)

        log(f"TCP Echo Server listening on {host}:{port}")
        log("Waiting for connections from Mac OS 9 emulator...")

        try:
            while True:
                conn, addr = server.accept()
                log(f"Connection from {addr[0]}:{addr[1]}")

                with conn:
                    while True:
                        data = conn.recv(4096)
                        if not data:
                            log(f"Connection from {addr[0]}:{addr[1]} closed")
                            break

                        log(f"Received {len(data)} bytes: {data[:64]!r}")
                        conn.sendall(data)
                        log(f"Echoed {len(data)} bytes back")

        except KeyboardInterrupt:
            log("Server shutting down...")
            sys.exit(0)


if __name__ == "__main__":
    main()
