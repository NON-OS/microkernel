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

"""A capability a capsule takes on development images first
(CAPSULE_DEV_OPTIONAL_CAPS, tools/nix/capsules-dev.json): a development seal
adds it to that capsule optional caps and ceiling, and to those of no other; a
release seal never reads it. The vfs DrivePackages (bit 48), for /pkg, and
the DriveModels of engine.tide (bit 49), for the models drive, until the release
trust set is sealed again with them; and the LocalSign of the Terminal (bit 33)
and ProcessSpawn (bit 44), for `nonos dev build` and `nonos dev run`, and its
Keyring (bit 28), for `nonos dev publish`, which a release terminal never holds (test_terminal_dev_caps.py); and the
ThreadRedirect of libc-test (bit 50, ADR 0002), which no release image grants
(scripts/check_thread_redirect_cap.py); and the LocalSign and ProcessSpawn of
cc-test, rustc-test and go-test, which their registry entries ask on a
development kernel alone (test_cc_test_dev_caps.py, test_go_test_dev_caps.py,
ADR 0006); and the ProcessSpawn of test262 and cpython
(test_test262_dev_caps.py, test_cpython_dev_caps.py); and the Debug of settle
(bit 8), for its line on a reply the kernel refused."""

import json
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import capsules  # noqa: E402

DRIVE_PACKAGES = 1 << 48
DRIVE_MODELS = 1 << 49
LOCAL_SIGN, PROCESS_SPAWN = 1 << 33, 1 << 44
THREAD_REDIRECT = 1 << 50
KEYRING, DEBUG = 1 << 28, 1 << 8
# Each capsule a development seal grants more, and what.
DEV_CAPS = {"vfs": DRIVE_PACKAGES, "tide": DRIVE_MODELS, "terminal": LOCAL_SIGN | PROCESS_SPAWN | KEYRING,
            "libc-test": THREAD_REDIRECT, "cc-test": LOCAL_SIGN | PROCESS_SPAWN,
            "rustc-test": LOCAL_SIGN | PROCESS_SPAWN, "go-test": LOCAL_SIGN | PROCESS_SPAWN,
            "agent": PROCESS_SPAWN, "test262": PROCESS_SPAWN, "cpython": PROCESS_SPAWN, "nox-settle": DEBUG}


def sealed(development):
    """The catalogue of a seal; a development one carries every dev_only
    capsule, so the whole development catalogue is compared to the release one."""
    old = capsules.DEVELOPMENT, capsules.SCOPE
    every = {e["slug"] for e in json.loads((ROOT / "tools/nix/capsules.json").read_text()) if e["dev_only"]}
    capsules.DEVELOPMENT, capsules.SCOPE = development, every if development else None
    try:
        return {e["slug"]: e for e in capsules.catalogue()}
    finally:
        capsules.DEVELOPMENT, capsules.SCOPE = old


class DevCaps(unittest.TestCase):
    def setUp(self):
        import os
        self.cwd = os.getcwd()
        os.chdir(ROOT)
        self.addCleanup(os.chdir, self.cwd)

    def test_a_development_seal_grants_each_its_cap_and_a_release_does_not(self):
        rel_all, dev_all = sealed(False), sealed(True)
        for slug, bit in DEV_CAPS.items():
            rel, dev = rel_all.get(slug), dev_all[slug]
            if rel is None:
                # A dev_only capsule (Tide, the tools): no release seal signs it at all.
                rel = {k: hex(int(dev[k], 16) & ~bit) for k in ("optional_caps", "caps_ceiling")}
                rel["required_caps"] = dev["required_caps"]
            for caps in ("optional_caps", "caps_ceiling"):
                self.assertEqual(int(rel[caps], 16) & bit, 0, f"{slug}: release {caps}")
                self.assertEqual(int(dev[caps], 16), int(rel[caps], 16) | bit, f"{slug}: development {caps}")
            self.assertEqual(dev["required_caps"], rel["required_caps"], f"{slug}: required caps")

    def test_no_other_capsule_changes(self):
        rel, dev = sealed(False), sealed(True)
        changed = [s for s in rel if s not in DEV_CAPS and rel[s] != dev[s]]
        self.assertEqual(changed, [])

    def test_the_named_rows_are_these(self):
        rows = json.loads((ROOT / "tools/nix/capsules-dev.json").read_text())
        named = {r["slug"]: r["dev_optional_caps"] for r in rows if r["dev_optional_caps"]}
        self.assertEqual(named, {s: hex(b) for s, b in DEV_CAPS.items()})


if __name__ == "__main__":
    unittest.main()
