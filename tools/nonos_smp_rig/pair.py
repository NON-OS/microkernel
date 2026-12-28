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
"""Two SimpleX cores on this machine, each over its WebSocket chat API, as
the window drives one (userland/capsule_simplex_ui/src/link), and one SMP
server: an invitation made by one and taken by the other, then text sent
each way. It shows the rig's server and the core's line speak to each
other before any guest boots."""

import base64
import json
import os
import re
import socket
import struct
import subprocess
import time

INVITATION = re.compile(r"(simplex:/invitation#[^\"\s]+|https://simplex\.chat/invitation#[^\"\s]+)")


class Chat:
    """One WebSocket to a core's chat API: commands out, its frames in."""

    def __init__(self, port, wait_s=120):
        end = time.time() + wait_s
        while True:
            try:
                self.s = socket.create_connection(("127.0.0.1", port), 2)
                break
            except OSError:
                if time.time() > end:
                    raise
                time.sleep(1)
        key = base64.b64encode(os.urandom(16)).decode()
        self.s.sendall((f"GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\n"
                        f"Connection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n").encode())
        head = b""
        while b"\r\n\r\n" not in head:
            head += self.s.recv(1)
        if b" 101 " not in head.split(b"\r\n")[0]:
            raise OSError(f"the core on {port} did not upgrade: {head[:40]!r}")
        self.buf, self.n = b"", 0
        self.s.settimeout(1)

    def send(self, cmd):
        self.n += 1
        self.s.sendall(frame(json.dumps({"corrId": str(self.n), "cmd": cmd}).encode(), os.urandom(4)))

    def _take(self, n):
        while len(self.buf) < n:
            got = self.s.recv(65536)
            if not got:
                raise EOFError("the core closed its channel")
            self.buf += got
        out, self.buf = self.buf[:n], self.buf[n:]
        return out

    def next(self):
        """The next frame as JSON, or None when none came within a second."""
        try:
            head = self._take(2)
        except socket.timeout:
            return None
        self.s.settimeout(None)
        n = head[1] & 0x7F
        if n == 126:
            n = struct.unpack(">H", self._take(2))[0]
        elif n == 127:
            n = struct.unpack(">Q", self._take(8))[0]
        body = self._take(n)
        self.s.settimeout(1)
        return json.loads(body)

    def until(self, pick, secs, what):
        end = time.time() + secs
        while time.time() < end:
            got = self.next()
            if got is not None and (found := pick(got)):
                return found
        raise TimeoutError(f"no {what} within {secs} s")


def frame(data, mask):
    """A client's text frame of `data`, masked with `mask`, as RFC 6455 has it."""
    n = len(data)
    size = bytes([0x80 | n]) if n < 126 else bytes([0x80 | 126]) + struct.pack(">H", n)
    return bytes([0x81]) + size + mask + bytes(b ^ mask[i % 4] for i, b in enumerate(data))


def kind(f):
    return f.get("resp", {}).get("type")


def invitation(f):
    return kind(f) == "invitation" and (m := INVITATION.search(json.dumps(f))) and m.group(1)


def says(text):
    return lambda f: kind(f) == "newChatItems" and text in json.dumps(f)


def pair(core, server, folder, ports=(15301, 15302), say=print):
    """Two cores of `core` in `folder` on `server`: invitation, then text
    each way. Raises when a step does not come."""
    procs = []
    try:
        for name, p in zip(("alice", "bob"), ports):
            log = open(os.path.join(folder, f"{name}.log"), "w")
            procs.append(subprocess.Popen([str(core), "-d", os.path.join(folder, name), "-s", server,
                                           "--user-display-name", name, "-y", "-p", str(p)],
                                          stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT))
        a, b = Chat(ports[0]), Chat(ports[1])
        a.send("/c")
        link = a.until(invitation, 60, "invitation")
        say("pair: alice made an invitation")
        b.send("/c " + link)
        a.until(lambda f: kind(f) == "contactConnected", 120, "connection at alice")
        b.until(lambda f: kind(f) == "contactConnected", 120, "connection at bob")
        say("pair: connected")
        a.send("@bob hello from alice")
        b.until(says("hello from alice"), 60, "text at bob")
        b.send("@alice hello from bob")
        a.until(says("hello from bob"), 60, "text at alice")
        say("pair: text went each way")
    finally:
        for p in procs:
            p.terminate()
            p.wait(timeout=30)
