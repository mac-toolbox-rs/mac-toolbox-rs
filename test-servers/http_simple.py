#!/usr/bin/env python3
"""
Simple HTTP Server for testing mac-toolbox-rs networking examples.

Responds to HTTP requests with a simple HTML page.
Run with: uv run http_simple.py
"""

import socket
import sys
from datetime import datetime


def log(msg: str) -> None:
    """Print timestamped log message."""
    timestamp = datetime.now().strftime("%H:%M:%S")
    print(f"[{timestamp}] {msg}", flush=True)


def handle_request(conn: socket.socket, addr: tuple) -> None:
    """Handle a single HTTP request."""
    try:
        # Read the request
        request = b""
        while True:
            chunk = conn.recv(1024)
            if not chunk:
                break
            request += chunk
            # HTTP request ends with \r\n\r\n
            if b"\r\n\r\n" in request:
                break

        if not request:
            return

        # Parse request line
        request_str = request.decode("utf-8", errors="ignore")
        lines = request_str.split("\r\n")
        if lines:
            log(f"Request: {lines[0]}")

        # Prepare response body
        body = """<!DOCTYPE html>
<html>
<head>
    <title>Mac Toolbox Test Server</title>
</head>
<body>
    <h1>Hello from Classic Mac OS Test Server!</h1>
    <p>This HTTP response was generated for testing mac-toolbox-rs networking.</p>
    <p>Server time: {}</p>
</body>
</html>
""".format(datetime.now().strftime("%Y-%m-%d %H:%M:%S"))

        body_bytes = body.encode("utf-8")

        # Build HTTP/1.0 response with Content-Length
        response = (
            b"HTTP/1.0 200 OK\r\n"
            b"Content-Type: text/html; charset=utf-8\r\n"
            b"Content-Length: " + str(len(body_bytes)).encode() + b"\r\n"
            b"Connection: close\r\n"
            b"\r\n"
        ) + body_bytes

        conn.sendall(response)
        log(f"Sent {len(response)} byte response to {addr[0]}:{addr[1]}")

    except Exception as e:
        log(f"Error handling request: {e}")


def main() -> None:
    """Run the HTTP server."""
    host = "0.0.0.0"
    port = 8080

    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as server:
        server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        server.bind((host, port))
        server.listen(5)

        log(f"HTTP Server listening on {host}:{port}")
        log("Waiting for HTTP requests from Mac OS 9 emulator...")

        try:
            while True:
                conn, addr = server.accept()
                log(f"Connection from {addr[0]}:{addr[1]}")

                with conn:
                    handle_request(conn, addr)

        except KeyboardInterrupt:
            log("Server shutting down...")
            sys.exit(0)


if __name__ == "__main__":
    main()
