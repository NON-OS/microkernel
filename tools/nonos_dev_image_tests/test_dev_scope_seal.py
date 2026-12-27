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
"""The seal itself, nonos_seal.__main__.main, run up to the store in a small
git tree (adr/0007-dev-set-scoped-tests.md, the seal harness): every step
before it stubbed, store_fit.store_fits replaced by a recorder that notes the
trust files and the dev_scope calls that ran, then stops the seal."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import __main__ as seal, capsules, dev_scope, store_fit  # noqa: E402

ROWS = json.loads((ROOT / "tools/nix/capsules.json").read_text())
PICK = {e["slug"]: e for e in ROWS if e["slug"] in ("echo", "cc-test") or not e["dev_only"]}
OTHER = next(s for s, e in PICK.items() if not e["dev_only"])
SMALL = [PICK[s] for s in (OTHER, "echo", "cc-test")]
ECHO, CC = PICK["echo"], PICK["cc-test"]
STORE = {"demo": [], "media": [], "linux": [], "dev": [{"path": "/capsules/echo.elf", "file": ECHO["trailer"]}]}


class Stop(Exception):
    pass


class SealHarness(unittest.TestCase):
    def run_seal(self, release, records, stops=Stop):
        """Runs the seal in a tree holding `records`; returns the dev_scope
        calls in order, and the trust files the recorder saw, or None when the
        seal stopped, with `stops`, before the store."""
        top = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.addCleanup(os.chdir, os.getcwd())
        (top / "tools/nix").mkdir(parents=True)
        (top / "tools/nix/capsules.json").write_text(json.dumps(SMALL))
        (top / "tools/nix/store.json").write_text(json.dumps(STORE))
        (top / "tools/nix/capsules-dev.json").write_text("[]")
        for p in records:
            (top / p).parent.mkdir(parents=True, exist_ok=True)
            (top / p).write_text("record")
        farm = top / "farm"
        for s in (OTHER, "echo"):
            (farm / s).mkdir(parents=True)
        os.chdir(top)
        for args in (["init", "-q"], ["add", "-A"], ["commit", "-qm", "tree"]):
            subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *args], check=True, capture_output=True)
        cfg = {"name": "case", "blocked": None, "release": release, "profile": "case", "about": "a case",
               "features": [], "enabled": ["nonos-release", "nonos-boot-aggregate"] if release else [],
               "store": {"linux": False, "media": False, "demo": False}}
        order, seen = [], []

        def spy(name):
            real = getattr(dev_scope, name)
            return mock.patch.object(dev_scope, name, side_effect=lambda *a: (order.append(name), real(*a))[1])

        def recorder(*_):
            seen.append(sorted(str(p) for p in Path("nonos-data/trust/capsules").glob("*")))
            raise Stop

        stubs = [mock.patch.object(seal, n) for n in ("preflight", "Tools", "market", "market_inputs", "needs", "release_set")]
        stubs += [mock.patch.object(seal, "nix_json", return_value=cfg), mock.patch.object(seal, "nix_build", return_value="/out"),
                  mock.patch.object(seal.go_tests, "prepare", return_value=[]), mock.patch.object(seal.go_std, "prepare", return_value=[]),
                  mock.patch.object(seal, "current_capsules", return_value=(str(farm), False)),
                  mock.patch.object(dev_scope, "nix_json", return_value=["echo"]),
                  mock.patch.object(store_fit, "store_fits", side_effect=recorder),
                  mock.patch.multiple(capsules, DEVELOPMENT=False, ATTR=None, SCOPE=None),
                  mock.patch.dict(os.environ, {"NONOS_HOST_TOOLS": str(top)}),
                  mock.patch.object(sys, "argv", ["nonos-seal", "--profile", "case", "--out", str(top / "out")])]
        stubs += [spy(n) for n in ("require", "prune", "release_clean")]
        for s in stubs:
            self.enterContext(s)
        with self.assertRaises(stops):
            seal.main()
        return order, (seen[0] if seen else None)

    def test_a_development_seal_prunes_before_the_store(self):
        order, seen = self.run_seal(False, [ECHO["trailer"], CC["cert"], CC["manifest"], CC["trailer"]])
        self.assertEqual(order, ["require", "prune"])
        self.assertEqual(seen, [ECHO["trailer"]])

    def test_a_release_seal_is_held_clean_before_the_store(self):
        order, seen = self.run_seal(True, [PICK[OTHER]["trailer"]])
        self.assertEqual((order, seen), (["release_clean"], [PICK[OTHER]["trailer"]]))
        order, seen = self.run_seal(True, [PICK[OTHER]["trailer"], CC["trailer"]], SystemExit)
        self.assertEqual((order, seen), (["release_clean"], None))
