#!/usr/bin/env python3
"""
TCP REPL Server for testing mac-toolbox-rs bidirectional chat example.

Provides a line-based protocol: reads lines, sends responses.
Run with: uv run tcp_repl.py
"""

import socket
import sys
import time
from datetime import datetime


def log(msg: str) -> None:
    """Print timestamped log message."""
    timestamp = datetime.now().strftime("%H:%M:%S")
    print(f"[{timestamp}] {msg}", flush=True)


def handle_client(conn: socket.socket, addr: tuple) -> None:
    """Handle a single client connection."""
    connect_time = time.time()
    log(f"Client connected from {addr[0]}:{addr[1]}")

    try:
        # Send welcome message
        welcome = "Welcome to TCP REPL! Type 'help' for commands.\n"
        conn.sendall(welcome.encode("utf-8"))

        buffer = ""
        while True:
            # Receive data
            data = conn.recv(1024)
            if not data:
                log(f"Client {addr[0]}:{addr[1]} disconnected")
                break

            # Decode and add to buffer
            buffer += data.decode("utf-8", errors="ignore")

            # Process complete lines
            while "\n" in buffer:
                line, buffer = buffer.split("\n", 1)
                line = line.rstrip("\r")

                if not line:
                    continue

                log(f"Received from {addr[0]}:{addr[1]}: {line!r}")

                # Handle commands
                response = process_command(line, connect_time)
                conn.sendall((response + "\n").encode("utf-8"))
                log(f"Sent response: {response!r}")

    except Exception as e:
        log(f"Error handling client {addr[0]}:{addr[1]}: {e}")


def process_command(cmd: str, connect_time: float) -> str:
    """Process a command and return the response."""
    cmd = cmd.strip().lower()

    if cmd == "help":
        return "Commands: help, status, time, quit, echo <message>"
    elif cmd == "status":
        uptime = int(time.time() - connect_time)
        return f"Connection uptime: {uptime}s"
    elif cmd == "time":
        return f"Server time: {datetime.now().strftime('%H:%M:%S')}"
    elif cmd == "quit":
        return "Goodbye!"
    elif cmd.startswith("echo "):
        message = cmd[5:]
        return f"Echo: {message}"
    else:
        return f"Echo: {cmd}"


def main() -> None:
    """Run the TCP REPL server."""
    host = "0.0.0.0"
    port = 8081

    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as server:
        server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        server.bind((host, port))
        server.listen(5)

        log(f"TCP REPL Server listening on {host}:{port}")
        log("Waiting for connections from Mac OS 9 emulator...")

        try:
            while True:
                conn, addr = server.accept()
                with conn:
                    handle_client(conn, addr)

        except KeyboardInterrupt:
            log("Server shutting down...")
            sys.exit(0)


if __name__ == "__main__":
    main()
