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

"""NKA-2026-147: the check of a release receipt. A receipt signed in the
nonos-receipt namespace by a key the allowed-signers file names, saying a
full commit and dirty=false, holds; another key, the git namespace, a byte
changed, a dirty receipt or a host path does not. The keys are throwaway
keys made in a temporary directory for each test; no release key is read."""

import contextlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_receipt_kit import verify  # noqa: E402

SHA = "0123456789abcdef0123456789abcdef01234567"
GOOD = {"commit": SHA, "dirty": False, "source_date_epoch": 1700000000,
        "toolchain": {"store_paths": {"rust": "3xf840m4c0wixllyjzvhkhqi3pzz19i3-rust"}}}


@unittest.skipUnless(shutil.which("ssh-keygen"), "ssh-keygen is not on PATH")
class Signed(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.dir)
        self.release, self.other = self.key("release"), self.key("other")
        with open(self.release + ".pub") as f:
            kind, pub = f.read().split()[:2]
        # As nonos-ci/release-allowed-signers writes it: for git commits.
        self.signers = self.path("allowed")
        with open(self.signers, "w") as f:
            f.write(f'# the release key\nrelease@nonos namespaces="git" {kind} {pub}\n')

    def path(self, name):
        return os.path.join(self.dir, name)

    def key(self, name):
        subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", name, "-f", self.path(name)],
                       check=True)
        return self.path(name)

    def receipt(self, body, key=None, namespace="nonos-receipt"):
        path = self.path("dev.json")
        with open(path, "w") as f:
            f.write(json.dumps(body, indent=1, sort_keys=True) + "\n")
        if os.path.exists(path + ".sig"):
            os.remove(path + ".sig")
        subprocess.run(["ssh-keygen", "-Y", "sign", "-q", "-f", key or self.release, "-n", namespace, path],
                       check=True, capture_output=True)
        return path

    def check(self, path, *extra):
        with contextlib.redirect_stdout(io.StringIO()):
            return verify.main([path, "--signers", self.signers, *extra])

    def test_a_receipt_signed_by_the_release_key_holds(self):
        self.assertEqual(self.check(self.receipt(GOOD)), 0)
        self.assertEqual(self.check(self.receipt(GOOD), "--commit", SHA), 0)

    def test_another_key_or_namespace_is_refused(self):
        self.assertEqual(self.check(self.receipt(GOOD, key=self.other)), 1)
        self.assertEqual(self.check(self.receipt(GOOD, namespace="git")), 1)

    def test_a_byte_changed_after_signing_is_refused(self):
        path = self.receipt(GOOD)
        with open(path, "a") as f:
            f.write(" ")
        self.assertEqual(self.check(path), 1)

    def test_a_signed_receipt_that_does_not_hold_is_refused(self):
        self.assertEqual(self.check(self.receipt(GOOD), "--commit", "f" * 40), 1)
        for bad in ({"dirty": True}, {"commit": SHA[:12]}, {"source_date_epoch": None},
                    {"about": "/home/alice/nonos"}, {"tool": "/nix/store/x-rust"}):
            self.assertEqual(self.check(self.receipt(dict(GOOD, **bad))), 1, bad)

    def test_no_signers_file_or_an_unfit_one_holds_no_receipt(self):
        path = self.receipt(GOOD)
        with open(self.signers, "a") as f:
            f.write("other@nonos ssh-ed25519 AAAA\n")
        self.assertEqual(self.check(path), 1)
        os.remove(self.signers)
        self.assertEqual(self.check(path), 1)

    def test_no_signature_is_refused(self):
        path = self.receipt(GOOD)
        os.remove(path + ".sig")
        self.assertEqual(self.check(path), 1)


class Signers(unittest.TestCase):
    def test_a_signers_file_names_ed25519_keys_of_one_identity(self):
        a, b = ("release@nonos", "ssh-ed25519", "AAAA"), ("release@nonos", "ssh-ed25519", "BBBB")
        self.assertEqual(verify.unfit([a, b]), [])
        for rows in ([], [a, ("release@nonos", "ssh-rsa", "CCCC")], [a, ("other@nonos", "ssh-ed25519", "DDDD")]):
            self.assertEqual(len(verify.unfit(rows)), 1, rows)

    def test_the_file_of_the_tree_is_fit_once_the_key_holder_commits_it(self):
        path = os.path.join(os.path.dirname(os.path.dirname(HERE)), verify.SIGNERS)
        if os.path.isfile(path):
            with open(path) as f:
                self.assertEqual(verify.unfit(verify.keys(f.read())), [])


if __name__ == "__main__":
    unittest.main()
