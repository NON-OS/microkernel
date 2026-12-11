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
"""PV3: each identifying kind found where it is, and not found where it is not."""

import argparse
import contextlib
import io
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from nonos_privacy import identifying  # noqa: E402


def pv3(*argv):
    ap = argparse.ArgumentParser()
    identifying.add(ap.add_subparsers())
    args = ap.parse_args(["pv3", *argv])
    out = io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
        code = args.func(args)
    return code, out.getvalue()


class Content(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)

    def check(self, text, *extra):
        path = Path(self.dir.name) / "published.txt"
        path.write_bytes(text.encode("utf-8") if isinstance(text, str) else text)
        return pv3(str(path), "--no-local-hostname", *extra)

    def found(self, kind, text, *extra):
        code, out = self.check(text, *extra)
        self.assertEqual(code, 1, out)
        self.assertIn(f"published.txt:1: {kind}:", out)
        self.assertIn("[pv3] FAIL 1 findings", out)

    def clean(self, text, *extra):
        code, out = self.check(text, *extra)
        self.assertEqual(code, 0, out)
        self.assertIn("[pv3] PASS 0 findings", out)

    def test_mac(self):
        self.found("mac", "link/ether 3c:22:fb:01:9a:7e brd")
        self.found("mac", "adapter 3C-22-FB-01-9A-7E up")
        self.clean("00:00:00:00:00:00 and ff:ff:ff:ff:ff:ff, at 12:30:45 and fe80::1")
        self.found("mac", "the QEMU NIC is 52:54:00:12:34:56")
        self.clean("the QEMU NIC is 52:54:00:12:34:56", "--allow-mac", "52:54:00:12:34:56")

    def test_machine_id(self):
        self.found("machine-id", "/etc/machine-id: 4f3c2a1b9e8d7c6b5a49382716f5e4d3")
        self.clean("sha256 prefix 4f3c2a1b9e8d7c6b5a49382716f5e4d3 of the image")
        self.clean("machine_id = " + "0" * 32)

    def test_home_path(self):
        self.found("home-path", "built in /home/alice/src/nonos")
        self.found("home-path", "open /Users/bob/Library/x")
        self.found("home-path", r"C:\Users\carol\AppData")
        self.found("home-path", "cd /home/user/kernel")
        self.clean("cd /home/user/kernel", "--allow-path", "/home/user/")
        self.clean("cp x /home/$USER/ and /Users/Shared/ and https://example.org/home/page/")

    def test_time_zone(self):
        self.found("time-zone", "TZ=Europe/Berlin make")
        self.found("time-zone", "/usr/share/zoneinfo/America/Argentina/Buenos_Aires")
        self.clean("clock UTC, not Europe/Berlin")
        self.clean("see docs/Europe-notes and Asia/ and the Pacific/ dir")

    def test_locale(self):
        self.found("locale", "LANG=de_DE.UTF-8 make")
        self.found("locale", "export LC_TIME=fr_FR")
        self.found("locale", "built under en_US.UTF-8")
        self.clean("LANG=C LC_ALL=C.UTF-8 LC_COLLATE=POSIX LANG=$LANG make")
        self.clean("the keymap en_US is a table name")

    def test_hostname(self):
        self.found("hostname", "built on Build-Box-7 today", "--hostname", "build-box-7")
        self.clean("built on build-box-77 today", "--hostname", "build-box-7")
        with mock.patch.object(identifying.socket, "gethostname", return_value="atlas-laptop"):
            code, out = pv3(self.write("ssh atlas-laptop"))
        self.assertEqual(code, 1, out)
        self.assertIn("hostname: atlas-laptop", out)

    def write(self, text):
        path = Path(self.dir.name) / "other.txt"
        path.write_text(text)
        return str(path)

    def test_binary_ascii_runs_and_git_dir_skipped(self):
        self.found("mac", b"\x00\x01\xffhw=3c:22:fb:01:9a:7e\x00\x02")
        git = Path(self.dir.name) / ".git"
        git.mkdir()
        (git / "config").write_text("email = a@b\n/home/alice/\n")
        (Path(self.dir.name) / "published.txt").write_text("nothing here")
        code, out = pv3(self.dir.name, "--no-local-hostname")
        self.assertEqual(code, 0, out)
        self.assertIn("PASS 0 findings in 1 files", out)

    def test_unreadable_input_exits_2(self):
        code, out = pv3(os.path.join(self.dir.name, "missing"), "--no-local-hostname")
        self.assertEqual(code, 2)
        self.assertIn("cannot read input", out)


if __name__ == "__main__":
    unittest.main()
