#!/usr/bin/env python3
"""
UDP Echo Server for testing mac-toolbox-rs networking examples.

Listens on port 9000 and echoes back all received datagrams.
Run with: uv run udp_echo.py
"""

import socket
import sys
from datetime import datetime


def log(msg: str) -> None:
    """Print timestamped log message."""
    timestamp = datetime.now().strftime("%H:%M:%S")
    print(f"[{timestamp}] {msg}", flush=True)


def main() -> None:
    """Run the UDP echo server."""
    host = "0.0.0.0"
    port = 9000

    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as server:
        server.bind((host, port))

        log(f"UDP Echo Server listening on {host}:{port}")
        log("Waiting for datagrams from Mac OS 9 emulator...")

        try:
            while True:
                data, addr = server.recvfrom(4096)
                log(f"Received {len(data)} bytes from {addr[0]}:{addr[1]}: {data[:64]!r}")

                server.sendto(data, addr)
                log(f"Echoed {len(data)} bytes back to {addr[0]}:{addr[1]}")

        except KeyboardInterrupt:
            log("Server shutting down...")
            sys.exit(0)


if __name__ == "__main__":
    main()
