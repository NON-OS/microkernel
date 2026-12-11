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

"""NKA-2026-147: no committed receipt named the commit it was built from in a
form anyone could check. nonos-receipt now writes the full sha, dirty=false
and the commit time as SOURCE_DATE_EPOCH, refuses a dirty tree, cuts store
paths to their names and refuses any other path of the host, so two builds of
one commit write identical bytes."""

import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from test_record import GIT, load

WHEN = "@1700000000 +0000"
STORE = "3xf840m4c0wixllyjzvhkhqi3pzz19i3-rust-minimal-1.94.0"


def build(result, about="a development image"):
    cfg = {"profile": "dev", "name": "dev", "about": about, "loader": "development", "rollback_index": 1,
           "network": False, "installer": False, "features": [], "kernel": "k", "bootloader": "b",
           "toolchain": {"rust": "1.94.0"}, "toolchain_paths": {"rust": "/nix/store/" + STORE}}
    (result / "capsules").mkdir(parents=True, exist_ok=True)
    (result / "capsules/catalogue.json").write_text("[]")
    (result / "nonos-build.json").write_text(json.dumps(
        {"config": cfg, "artifacts": {"capsules/catalogue.json": "aa"}, "boundary": "b"}))


class Release(unittest.TestCase):
    def setUp(self):
        self.mod = load()
        self.root = Path(tempfile.mkdtemp())
        self.result = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.root)
        self.addCleanup(shutil.rmtree, self.result)
        (self.root / "tools/nix").mkdir(parents=True)
        for name, text in (("flake.lock", '{"nodes": {}}'), ("tools/nix/sources.txt", ""),
                           ("tools/nix/git-sources.json", '{"sources": {}}'), ("rust-toolchain.toml", "[toolchain]\n")):
            (self.root / name).write_text(text)
        build(self.result)
        subprocess.run([*GIT, "init", "-q", str(self.root)], check=True)
        self.commit()

    def commit(self):
        env = dict(os.environ, GIT_AUTHOR_DATE=WHEN, GIT_COMMITTER_DATE=WHEN)
        subprocess.run([*GIT, "-C", str(self.root), "add", "-A"], check=True)
        subprocess.run([*GIT, "-C", str(self.root), "commit", "-qm", "c"], check=True, env=env)

    def head(self):
        return subprocess.run([*GIT, "-C", str(self.root), "rev-parse", "HEAD"],
                              capture_output=True, text=True, check=True).stdout.strip()

    def test_the_receipt_names_the_full_commit_and_its_time(self):
        r = self.mod.receipt(self.root, self.result)
        self.assertEqual((r["commit"], len(r["commit"])), (self.head(), 40))
        self.assertIs(r["dirty"], False)
        self.assertEqual(r["source_date_epoch"], 1700000000)

    def test_a_dirty_tree_gets_no_receipt(self):
        (self.root / "rust-toolchain.toml").write_text("[toolchain]\nchannel = \"x\"\n")
        with self.assertRaises(SystemExit) as e:
            self.mod.receipt(self.root, self.result)
        self.assertIn("refusing to write a receipt from a dirty tree", str(e.exception))
        self.assertIn("rust-toolchain.toml", str(e.exception))
        self.assertFalse((self.root / "receipts").exists())
        self.assertIs(self.mod.receipt(self.root, self.result, dirty_ok=True)["dirty"], True)

    def test_the_receipt_it_rewrites_leaves_the_tree_clean(self):
        self.mod.record(self.mod.receipt(self.root, self.result), self.root / "receipts", self.root)
        self.commit()
        (self.root / "receipts/dev.json").write_text("{}\n")
        self.assertIs(self.mod.receipt(self.root, self.result)["dirty"], False)

    def test_a_store_path_is_cut_to_its_name(self):
        r = self.mod.receipt(self.root, self.result)
        self.assertEqual(r["toolchain"]["store_paths"]["rust"], STORE)
        self.assertNotIn("/nix/store/", json.dumps(r))

    def test_a_host_path_is_refused(self):
        for planted in ("built in /home/alice/nonos", "/tmp/nix-build-1", "/Users/bob/src", "/root/.cargo"):
            build(self.result, about=planted)
            with self.assertRaises(SystemExit) as e:
                self.mod.receipt(self.root, self.result)
            self.assertIn("names the build host", str(e.exception), planted)
            self.assertIn("/config/about", str(e.exception))

    def test_the_account_that_built_it_is_refused(self):
        pin = self.mod.pin
        for planted in ("/srv/builder7/nonos", "~builder7/x", "builder7@host"):
            with self.assertRaises(SystemExit, msg=planted):
                pin.clean({"a": planted}, ["builder7"])
        held = {"a": "target/tmp/x", "b": "user-files", "c": "builder7s", "d": "the policy root"}
        self.assertEqual(pin.clean(held, ["builder7", "user"]), held)

    def test_two_builds_of_one_commit_write_identical_bytes(self):
        out = []
        for _ in range(2):
            self.mod.record(self.mod.receipt(self.root, self.result), self.root / "receipts", self.root)
            out.append((self.root / "receipts/dev.json").read_bytes())
        self.assertEqual(out[0], out[1])
        self.assertIn(b'"source_date_epoch": 1700000000', out[0])
        for host in (str(self.root), str(self.result), "/tmp/"):
            self.assertNotIn(host.encode(), out[0])


if __name__ == "__main__":
    unittest.main()
