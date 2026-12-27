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
"""The four DarkFi contents in one command (darkfi.py): what the machine
lacks named at once before any build; the builds docs/using/darkfi.md names,
in their order, each with the toolchain they check for; a run cut short
going on from its last stamp and stopping at the step that failed; and each
content kept in the cache only when it holds its pin, one that does not
named with what it gives and what is pinned."""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from nonos_market_catalogue import source_content
from nonos_market_catalogue.digest import blake3

from . import darkfi


class Done:
    def __init__(self, rc=0, out=""):
        self.returncode, self.stdout = rc, out


class Tree(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.work = Path(self.d.name, "work")
        self.work.mkdir()

    def tearDown(self):
        self.d.cleanup()


class Lacking(Tree):
    def test_everything_lacking_is_named_at_once(self):
        def run(cmd, **_):
            return Done(out="stable\n" if cmd[1] == "toolchain" else "")
        got = darkfi.lacking(self.work, which=lambda t: None if t in ("chroot", "b3sum") else t, run=run,
                             euid=lambda: 1000, free=lambda w: 5 << 30)
        joined = "\n".join(got)
        for said in ("chroot: not on PATH", "b3sum: not on PATH", f"rustup toolchain {darkfi.RUST}",
                     "root:", "disk: 5 GiB free"):
            self.assertIn(said, joined)
        self.assertEqual(len(got), 5, got)

    def test_a_toolchain_without_its_std_names_each_target(self):
        def run(cmd, **_):
            return Done(out=f"{darkfi.RUST}-x86_64-unknown-linux-gnu\n" if cmd[1] == "toolchain"
                        else "x86_64-unknown-linux-gnu\n")
        got = darkfi.lacking(self.work, which=lambda t: t, run=run, euid=lambda: 0, free=lambda w: 1 << 40)
        self.assertEqual(got, [f"rust std {t} for {darkfi.RUST}: rustup target add --toolchain {darkfi.RUST} {t}"
                               for t in darkfi.TARGETS])

    def test_a_ready_machine_lacks_nothing(self):
        def run(cmd, **_):
            return Done(out=darkfi.RUST if cmd[1] == "toolchain" else " ".join(darkfi.TARGETS))
        self.assertEqual(darkfi.lacking(self.work, which=lambda t: t, run=run, euid=lambda: 0,
                                        free=lambda w: 1 << 40), [])


class Steps(Tree):
    def test_the_builds_run_in_the_order_the_page_names(self):
        names = [s for s, _ in darkfi.steps(self.work)]
        self.assertEqual(names, ["clone", "build-drk", "build-darkfid", "build-minerd", "build-darkirc",
                                 "wallet-box", "darkirc-box", "app-root", "app-mesa", "app-build", "app-pack"])
        for _, cmd in darkfi.steps(self.work)[1:]:
            self.assertTrue(Path(cmd[0]).is_file(), cmd[0])

    def test_a_run_goes_on_from_its_stamps_and_stops_at_a_failure(self):
        ran, envs = [], []

        def run(cmd, env=None):
            ran.append(cmd)
            envs.append(env)
            return Done(rc=1 if "darkfi-wallet-box.sh" in cmd[0] else 0)
        with self.assertRaises(SystemExit) as stop:
            darkfi.run_steps(self.work, run=run, say=lambda line: None)
        self.assertIn("wallet-box failed", str(stop.exception))
        self.assertEqual(len(ran), 6)
        self.assertTrue(all(e["RUSTUP_TOOLCHAIN"] for e in envs))
        ran.clear()
        with self.assertRaises(SystemExit):
            darkfi.run_steps(self.work, run=run, say=lambda line: None)
        self.assertEqual(len(ran), 1, "the five steps done are not run again")
        self.assertIn("darkfi-wallet-box.sh", ran[0][0])


class Held(Tree):
    def lay(self, package, body):
        tree = self.work / darkfi.CONTENT[package]
        if tree.suffix == ".tar":
            return
        (tree / "usr/bin").mkdir(parents=True)
        (tree / "usr/bin" / package).write_bytes(body)

    def pin(self, package, body):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / package / "usr/bin").mkdir(parents=True)
            (Path(d) / package / "usr/bin" / package).write_bytes(body)
            b = source_content.bundled(Path(d), package)
        return blake3(b), len(b)

    def test_a_content_that_holds_is_kept_and_one_that_does_not_is_named(self):
        kept = Path(self.d.name, "cache")
        pinned = {p: ("0" * 64, 1) for p in darkfi.CONTENT}
        self.lay("darkfi-drk", b"drk as pinned")
        pinned["darkfi-drk"] = self.pin("darkfi-drk", b"drk as pinned")
        self.lay("darkfi-darkfid", b"darkfid, other bytes")
        got = darkfi.held(self.work, kept, pinned)
        self.assertTrue((kept / f"{pinned['darkfi-drk'][0]}.tar").is_file())
        joined = "\n".join(got)
        self.assertNotIn("darkfi-drk", joined)
        self.assertIn(f"darkfi-darkfid: gives {self.pin('darkfi-darkfid', b'darkfid, other bytes')[0]}", joined)
        self.assertIn(f"the lock pins {'0' * 64}", joined)
        self.assertIn("darkfi-darkirc: the builds left no", joined)
        self.assertIn("darkfi-app: the builds left no", joined)
        self.assertEqual(len(list(kept.iterdir())), 1, "only the content that holds is kept")


class Command(Tree):
    def test_check_builds_nothing(self):
        done = subprocess.run([sys.executable, str(darkfi.ROOT / "tools/nonos-darkfi-contents"), "--check",
                               "--work", str(self.work)],
                              capture_output=True, text=True, env=dict(os.environ, PATH="/nonexistent"))
        self.assertEqual(done.returncode, 1)
        self.assertIn("git: not on PATH", done.stdout)
        self.assertFalse((self.work / ".done").exists())

    def test_a_run_on_a_machine_that_lacks_something_builds_nothing(self):
        done = subprocess.run([sys.executable, str(darkfi.ROOT / "tools/nonos-darkfi-contents"),
                               "--work", str(self.work)], capture_output=True, text=True,
                              env=dict(os.environ, PATH="/nonexistent"))
        self.assertEqual(done.returncode, 1)
        self.assertIn("lacking; nothing built", done.stdout)
        self.assertFalse((self.work / ".done").exists())


if __name__ == "__main__":
    unittest.main()
