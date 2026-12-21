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
"""CMP-BRW without a browser: the pages are the same bytes every time and
carry their report script, the server takes only a well-formed report for
a page it serves, and the table counts a load that never reported.

    python3 -m unittest benchmarks/browser/test_browser.py"""

import os
import stat
import sys
import tempfile
import time
import unittest
import zipfile
import urllib.error
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import pages  # noqa: E402
import run  # noqa: E402
import unzip  # noqa: E402
from server import Server  # noqa: E402


def archive(path, members):
    """A zip of (name, mode) members, the mode recorded as a Unix zip does."""
    with zipfile.ZipFile(path, "w") as z:
        for name, mode in members:
            info = zipfile.ZipInfo(name)
            info.external_attr = (stat.S_IFREG | mode) << 16
            z.writestr(info, b"x")


class Browser(unittest.TestCase):
    def test_every_page_is_fixed_and_reports(self):
        for name in pages.PAGES:
            a, b = pages.page(name), pages.page(name)
            self.assertEqual(a, b, name)
            self.assertIn(f"/report?page={name}&load=".encode(), a)
        with self.assertRaises(KeyError):
            pages.page("nope")

    def test_server_serves_pages_and_takes_reports(self):
        srv = Server()
        base = f"http://127.0.0.1:{srv.port}"
        try:
            self.assertEqual(urllib.request.urlopen(f"{base}/page/grid").read(), pages.page("grid"))
            with self.assertRaises(urllib.error.HTTPError):
                urllib.request.urlopen(f"{base}/page/nope")
            urllib.request.urlopen(f"{base}/report?page=grid&load=abc&fcp=1").read()
            urllib.request.urlopen(f"{base}/report?page=evil&load=1&fcp=1").read()
            self.assertIsNone(srv.wait("grid", 0.3))
            urllib.request.urlopen(f"{base}/report?page=grid&load=120.5&fcp=130").read()
            self.assertEqual(srv.wait("grid", 2), (120.5, 130.0))
        finally:
            srv.close()

    def test_table_counts_failures_and_skips_missing_paint(self):
        lines = ["BRW firefox text load_ms=300.0 fcp_ms=310.0", "BRW firefox text load_ms=100.0 fcp_ms=-1.0",
                 "BRW firefox text load_ms=200.0 fcp_ms=210.0", "BRW firefox text FAIL no report within 60 s"]
        t = run.table(lines)
        self.assertIn("| firefox | text | 3 | 200 (100-300) | 310 (210-310) | 1 |", t)

    def test_unzip_keeps_the_mode_of_every_helper(self):
        with tempfile.TemporaryDirectory() as d:
            zp = os.path.join(d, "c.zip")
            archive(zp, [("chrome-linux64/chrome", 0o755), ("chrome-linux64/chrome_crashpad_handler", 0o755),
                         ("chrome-linux64/resources.pak", 0o644)])
            unzip.extract(zp, os.path.join(d, "out"))
            mode = lambda n: stat.S_IMODE(os.stat(os.path.join(d, "out", "chrome-linux64", n)).st_mode)
            self.assertEqual(mode("chrome_crashpad_handler"), 0o755)
            self.assertEqual(mode("chrome"), 0o755)
            self.assertEqual(mode("resources.pak"), 0o644)

    def test_unzip_refuses_a_path_outside_its_directory(self):
        with tempfile.TemporaryDirectory() as d:
            zp = os.path.join(d, "bad.zip")
            archive(zp, [("ok", 0o644), ("../escaped", 0o644)])
            with self.assertRaises(ValueError):
                unzip.extract(zp, os.path.join(d, "out"))
            self.assertFalse(os.path.exists(os.path.join(d, "escaped")))
            self.assertFalse(os.path.exists(os.path.join(d, "out", "ok")))

    def test_a_dead_browser_fails_its_load_at_once(self):
        srv = Server()
        try:
            t0 = time.monotonic()
            self.assertIsNone(srv.wait("grid", 30, alive=lambda: False))
            self.assertLess(time.monotonic() - t0, 1)
        finally:
            srv.close()

    def test_chromium_never_asks_the_desktop_keyring(self):
        argv = run.browsers.command("chromium", "/pins", "/p", "http://x")
        self.assertIn("--password-store=basic", argv)
        self.assertEqual(argv[-1], "http://x")

    def test_chromium_drops_its_sandbox_only_as_root(self):
        argv = run.browsers.command("chromium", "/pins", "/p", "http://x")
        self.assertEqual("--no-sandbox" in argv, os.geteuid() == 0)


if __name__ == "__main__":
    unittest.main()
