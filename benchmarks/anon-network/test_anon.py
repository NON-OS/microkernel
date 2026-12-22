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
"""CMP-NET without the network: a fake SOCKS5 proxy on the loopback that
answers the handshake and then serves an HTTP answer itself, so the
fetch, its checks and its refusals, the bootstrap watch, the pin and the
table are held with no Tor relay in reach. The clients themselves are
held by test_clients.py.

    python3 -m unittest benchmarks/anon-network/test_anon.py"""

import hashlib
import os
import random
import socket
import sys
import tempfile
import threading
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import run  # noqa: E402
import socks  # noqa: E402
import summary  # noqa: E402
from fetch import fetch  # noqa: E402

BODY = b"x" * 70000


def proxy(reply=0, status=b"200 OK", users=None):
    """A one-connection fake proxy; its port. `users` collects usernames."""
    srv = socket.socket()
    srv.bind(("127.0.0.1", 0))
    srv.listen(1)

    def serve():
        c, _ = srv.accept()
        with c:
            r = lambda n: socks.recv_exact(c, n)
            r(3)
            c.sendall(b"\x05\x02")
            _, n = r(2)
            user = r(n)
            r(r(1)[0])
            if users is not None:
                users.append(user.decode())
            c.sendall(b"\x01\x00")
            r(4)
            r(r(1)[0] + 2)
            c.sendall(bytes([5, reply, 0, 1]) + b"\x00" * 6)
            if reply == 0:
                c.recv(4096)
                c.sendall(b"HTTP/1.0 " + status + b"\r\nContent-Length: 70000\r\n\r\n" + BODY)
        srv.close()

    threading.Thread(target=serve, daemon=True).start()
    return srv.getsockname()[1]


class Anon(unittest.TestCase):
    def test_fetch_times_and_hashes_the_body(self):
        users = []
        ttfb, n, rate, sha = fetch(proxy(users=users), "http://example.test/f", "run0-fetch3", timeout=5)
        self.assertEqual((n, sha), (len(BODY), hashlib.sha256(BODY).hexdigest()))
        self.assertGreater(ttfb, 0)
        self.assertEqual(users, ["run0-fetch3"])

    def test_refused_connect_raises(self):
        with self.assertRaises(socks.Refused):
            fetch(proxy(reply=5), "http://example.test/f", "u", timeout=5)

    def test_error_status_raises(self):
        with self.assertRaises(socks.Refused):
            fetch(proxy(status=b"404 Not Found"), "http://example.test/f", "u", timeout=5)

    def test_the_pin_is_the_fetch_script_pin(self):
        url, sha = run.pin()
        self.assertTrue(url.endswith("tor-expert-bundle-linux-x86_64-16.0.4.tar.gz"))
        self.assertEqual(sha, "a5ac5838df392c793e98170ff86b4de01d85e9ac11a6471e5c8b6b60c83fc6c7")

    def test_table_counts_failures_and_takes_ranks(self):
        lines = ["NET tor bootstrap_s=10.00", "NET tor bootstrap_s=30.00", "NET tor bootstrap_s=20.00",
                 "NET tor fetch ttfb_ms=900.0 mib_s=1.000 bytes=5", "NET tor fetch ttfb_ms=100.0 mib_s=3.000 bytes=5",
                 "NET tor fetch FAIL timed out", "NET arti bootstrap FAIL within 600 s"]
        t = summary.table(lines)
        self.assertIn("| tor | 20.0 (10.0-30.0) | 900 / 900 | 3.0 (1.0-3.0) | 2 | 1 |", t)
        self.assertIn("| arti | none | none | none | 0 | 1 |", t)

    def test_any_lines_give_a_table(self):
        rng = random.Random(0)
        words = ["NET", "tor", "nym", "bootstrap_s=", "fetch", "ttfb_ms=", "mib_s=", "bytes=", "FAIL",
                 "1", "2.5", "1.2.3", ".", "-3", " "]
        for _ in range(2000):
            lines = ["".join(rng.choice(words) for _ in range(rng.randrange(12))) for _ in range(rng.randrange(6))]
            lines.append("NET tor bootstrap_s=1.2.3")
            self.assertTrue(summary.table(lines).startswith("| Client |"))


if __name__ == "__main__":
    unittest.main()
