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
"""What a record is written beside: the machine, the commit, the images'
digests, and the TCP sink the virtio-net figure sends to.

The user network of QEMU gives the guest the host at 10.0.2.2 and carries a
connection there to the loopback of the host, so the sink listens on
127.0.0.1. It answers one byte each time a connection has delivered
another TOTAL bytes, which the probe waits for before it stops its clock."""

import hashlib
import os
import socket
import subprocess
import threading

PORT = 5201
TOTAL = 64 << 20


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while block := f.read(1 << 20):
            h.update(block)
    return h.hexdigest()


def commit(root):
    r = subprocess.run(["git", "-C", str(root), "rev-parse", "HEAD"], capture_output=True, text=True)
    return r.stdout.strip() or "unknown"


def cpu_model():
    try:
        with open("/proc/cpuinfo") as f:
            for line in f:
                if line.startswith("model name"):
                    return line.split(":", 1)[1].strip()
    except OSError:
        pass
    return "unknown"


def accel():
    """kvm where nonos-qemu will take it (tools/nonos_qemu/machine.py), else tcg."""
    return "kvm" if os.access("/dev/kvm", os.R_OK | os.W_OK) else "tcg"


def drain(conn):
    got = 0
    with conn:
        while block := conn.recv(1 << 16):
            before = got
            got += len(block)
            for _ in range(got // TOTAL - before // TOTAL):
                conn.sendall(b"k")


def sink(port=PORT):
    """A listening socket, each connection drained on its own thread; close
    the socket to stop it."""
    srv = socket.create_server(("127.0.0.1", port))

    def serve():
        while True:
            try:
                conn, _ = srv.accept()
            except OSError:
                return
            threading.Thread(target=drain, args=(conn,), daemon=True).start()

    threading.Thread(target=serve, daemon=True).start()
    return srv
