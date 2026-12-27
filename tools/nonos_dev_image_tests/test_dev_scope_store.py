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
"""The store of a scoped seal (adr/0007-dev-set-scoped-tests.md): an entry of
a dev_only capsule the seal does not carry stops it, however it is spelt and
whichever of its files it names, on a release every dev_only entry does, and
the groups the seal walks are those store_groups.packed chooses."""

import json
import os
import re
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_preflight import store_groups  # noqa: E402
from nonos_seal import capsules, dev_scope, store as image_store  # noqa: E402

ROWS = json.loads((ROOT / "tools/nix/capsules.json").read_text())
ECHO = next(e for e in ROWS if e["slug"] == "echo")
ELF = f"{ECHO['dir']}/target/{ECHO['target']}/release/{ECHO['bin']}"
GROUP4 = {"attack", "echo", "sh", "shield-vectors"}
ATTACK = [e for e in ROWS if e["slug"] == "attack"]
NONE = {"linux": False, "media": False, "demo": False}


class ScopedStore(unittest.TestCase):
    def setUp(self):
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(ROOT)
        self.enterContext(mock.patch.object(image_store, "zoneinfo_entries", return_value=[]))
        # The store named here is never packed: the sample media are not made.
        self.enterContext(mock.patch.object(image_store.subprocess, "run"))

    def entries(self, development, scope, enabled=(), store=NONE, catalogue=ATTACK):
        with mock.patch.multiple(capsules, DEVELOPMENT=development, SCOPE=scope):
            return image_store.store_entries(store, "/caps", "/linux", catalogue, set(enabled), "/out")

    def one(self, path, group="dev", development=True, scope=GROUP4 - {"echo"}):
        """The store of a tree whose `group` names `path` alone."""
        top = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (top / "tools/nix").mkdir(parents=True)
        (top / "tools/nix/capsules.json").write_text(json.dumps(ROWS))
        groups = {g: [] for g in ("demo", "media", "linux", "dev")}
        groups[group] = [{"path": "/capsules/x", "file": path}]
        (top / "tools/nix/store.json").write_text(json.dumps(groups))
        os.chdir(top)
        return self.entries(development, scope, store={"linux": False, "media": False, "demo": group == "demo"})

    def test_the_dev_group_stops_at_the_elf_of_a_capsule_not_carried(self):
        self.entries(True, GROUP4)
        with self.assertRaisesRegex(SystemExit, f"{re.escape(ELF)} is a file of echo"):
            self.entries(True, GROUP4 - {"echo"})

    def test_each_trust_path_of_a_capsule_not_carried_stops_it(self):
        for key in ("cert", "manifest", "trailer"):
            with self.subTest(key=key), self.assertRaisesRegex(SystemExit, f"{re.escape(ECHO[key])} is a file of echo"):
                self.one(ECHO[key])
            self.one(ECHO[key], scope=GROUP4)

    def test_its_target_directory_and_other_spellings_stop_it(self):
        other = f"{ECHO['dir']}/target/{ECHO['target']}/release/echo.d"
        with self.assertRaisesRegex(SystemExit, "is a file of echo"):
            self.one(other)
        for spelt in ("./" + ELF, ELF.replace("/target/", "//target/"), "/" + ELF, "../" + ELF, ".."):
            with self.subTest(spelt=spelt), self.assertRaisesRegex(SystemExit, "not a path in normal form"):
                self.one(spelt, scope=GROUP4)

    def test_the_java_test_pack_stops_it_when_java_test_is_not_carried(self):
        with self.assertRaisesRegex(SystemExit, "target/upstream-java-test/share/java-test.pack is a file of java-test"):
            self.entries(True, GROUP4, ["nonos-capsule-java-test"])
        self.entries(True, GROUP4 | {"java-test"}, ["nonos-capsule-java-test"])

    def test_a_release_refuses_every_dev_only_entry_without_reading_scope(self):
        with self.assertRaisesRegex(SystemExit, "is a file of echo"):
            self.one(ELF, group="demo", development=False, scope=None)
        self.one(ELF, group="demo", development=True, scope=GROUP4)
        with self.assertRaisesRegex(SystemExit, "names the dev_only capsules it carries"):
            self.entries(True, None)

    def test_the_groups_walked_are_those_packed_chooses(self):
        cases = [({}, ()), ({"std_tests": True}, ()), ({"wasm_spec": True}, ()),
                 ({}, ("nonos-capsule-spawn-proof",)), ({}, ("nonos-capsule-java-test",))]
        every = {e["slug"] for e in ROWS if e["dev_only"]}
        for store, enabled in cases:
            for release in (False, True):
                if release and (store or enabled):
                    continue
                with self.subTest(store=store, enabled=enabled, release=release), \
                        mock.patch.object(dev_scope, "refuse_store") as walk:
                    self.entries(not release, None if release else every, enabled, store, [])
                    self.assertEqual(walk.call_args.args[1],
                                     store_groups.packed({"release": release, "store": store}, set(enabled)))
