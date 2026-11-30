#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""The host side of go_proof's network checks, run beside a QEMU boot with
user-mode networking, where the guest reaches the host at 10.0.2.2.

TCP 4590: each connection gets back what it sends. A connection that sends
100000 bytes is closed once they are echoed, so the guest reads end of
file; one that sends nothing is held open until the guest closes it.
UDP 4591: each datagram is sent back to where it came from.
TCP 4592 stays closed, for the refused-connection check.
"""
import socket
import sys
import threading

ECHO_CLOSE_AFTER = 100000


def tcp_client(conn):
    with conn:
        echoed = 0
        while echoed < ECHO_CLOSE_AFTER:
            b = conn.recv(65536)
            if not b:
                return
            conn.sendall(b)
            echoed += len(b)


def tcp_server(port):
    s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind(("127.0.0.1", port))
    s.listen(16)
    while True:
        conn, _ = s.accept()
        threading.Thread(target=tcp_client, args=(conn,), daemon=True).start()


def udp_server(port):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind(("127.0.0.1", port))
    while True:
        b, peer = s.recvfrom(65536)
        s.sendto(b, peer)


if __name__ == "__main__":
    tcp = int(sys.argv[1]) if len(sys.argv) > 1 else 4590
    threading.Thread(target=tcp_server, args=(tcp,), daemon=True).start()
    threading.Thread(target=udp_server, args=(tcp + 1,), daemon=True).start()
    print(f"host_echo: tcp {tcp}, udp {tcp + 1}", flush=True)
    threading.Event().wait()
