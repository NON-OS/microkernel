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
"""One timed fetch through the proxy: the time to the first byte of the
answer, counted from before the SOCKS connect, so it holds building the
circuit; then the whole body, its rate, and its sha256 checked against the
pin of the file fetched, so a wrong or short answer is never a fast one."""

import hashlib
import ssl
import time
from urllib.parse import urlsplit

import socks

# HTTP/1.0, so the body is never chunked and its hash is of the file alone.
# A body past CAP is refused: the files a run fetches are a few MiB.
CAP = 64 << 20


def fetch(port, url, user, timeout=120.0):
    """(ttfb in ms, body bytes, MiB a second, sha256 of the body)."""
    u = urlsplit(url)
    tls = u.scheme == "https"
    t0 = time.perf_counter()
    s = socks.connect(port, u.hostname, u.port or (443 if tls else 80), user, timeout)
    if tls:
        s = ssl.create_default_context().wrap_socket(s, server_hostname=u.hostname)
    with s:
        path = (u.path or "/") + (f"?{u.query}" if u.query else "")
        s.sendall(f"GET {path} HTTP/1.0\r\nHost: {u.hostname}\r\nConnection: close\r\n\r\n".encode())
        first = s.recv(65536)
        ttfb = time.perf_counter() - t0
        data = bytearray(first)
        while first:
            try:
                first = s.recv(65536)
            except OSError as e:
                raise socks.Refused(f"{e} after {len(data)} bytes") from e
            data += first
            if len(data) > CAP:
                raise socks.Refused(f"the answer passed {CAP} bytes")
        took = time.perf_counter() - t0
    head, _, body = bytes(data).partition(b"\r\n\r\n")
    status = head.split(b" ", 2)[1:2]
    if status != [b"200"]:
        raise socks.Refused(f"the server answered {head[:40]!r}")
    rate = len(body) / (1 << 20) / max(took - ttfb, 1e-9)
    return ttfb * 1000, len(body), rate, hashlib.sha256(body).hexdigest()
