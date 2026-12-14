"""Echo servers for the guest's network tests: TCP and UDP on 127.0.0.1:7007.
QEMU's user network gives the guest this host as 10.0.2.2. Every connection
and datagram is logged with a time, so a run can be checked from this side."""
import socket, socketserver, sys, threading, time

PORT = 7007
def log(*a):
    print(time.strftime("%H:%M:%S"), *a, flush=True)

class Tcp(socketserver.BaseRequestHandler):
    def handle(self):
        log("tcp open", self.client_address)
        total = 0
        while True:
            data = self.request.recv(4096)
            if not data:
                break
            total += len(data)
            log("tcp data", self.client_address, data[:60])
            self.request.sendall(data)
        log("tcp close", self.client_address, total, "bytes")

class Udp(socketserver.BaseRequestHandler):
    def handle(self):
        data, sock = self.request
        log("udp data", self.client_address, data[:60])
        sock.sendto(data, self.client_address)

socketserver.ThreadingTCPServer.allow_reuse_address = True
tcp = socketserver.ThreadingTCPServer(("127.0.0.1", PORT), Tcp)
udp = socketserver.ThreadingUDPServer(("127.0.0.1", PORT), Udp)
threading.Thread(target=udp.serve_forever, daemon=True).start()
log("listening on 127.0.0.1", PORT)
tcp.serve_forever()
