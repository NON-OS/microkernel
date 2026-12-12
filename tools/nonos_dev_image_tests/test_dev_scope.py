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
"""The carried set of a development seal (adr/0007-dev-set-scoped-tests.md):
the scoped catalogue, the list the flake hands over, and require. The trust
tree is test_dev_scope_tree.py, the store test_dev_scope_store.py."""

import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import capsules, dev_scope  # noqa: E402

ROWS = json.loads((ROOT / "tools/nix/capsules.json").read_text())
DEV = {e["slug"] for e in ROWS if e["dev_only"]}
REST = {e["slug"] for e in ROWS if not e["dev_only"]}
GROUP4 = ["attack", "echo", "sh", "shield-vectors"]
OTHER = next(e for e in ROWS if not e["dev_only"])


def seal(development, scope):
    """capsules.DEVELOPMENT and SCOPE for one case, run from the root."""
    return mock.patch.multiple(capsules, DEVELOPMENT=development, SCOPE=scope)


def cfg(enabled=(), **store):
    return {"release": False, "enabled": list(enabled), "store": store}


class DevScope(unittest.TestCase):
    def setUp(self):
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(ROOT)

    def slugs(self, development, scope):
        with seal(development, scope):
            return {e["slug"] for e in capsules.catalogue()}

    def test_a_scoped_catalogue_holds_the_rest_and_the_scope_alone(self):
        self.assertEqual(len(REST), 170)
        self.assertEqual(self.slugs(True, {"cc-test"}), REST | {"cc-test"})

    def test_a_development_catalogue_without_a_scope_exits(self):
        with self.assertRaises(SystemExit):
            self.slugs(True, None)

    def test_an_empty_scope_holds_no_dev_only_and_require_names_the_dev_group(self):
        self.assertEqual(self.slugs(True, set()), REST)
        with seal(True, set()), tempfile.TemporaryDirectory() as farm:
            for s in REST:
                os.mkdir(os.path.join(farm, s))
            with self.assertRaisesRegex(SystemExit, ", ".join(GROUP4)):
                dev_scope.require(farm, capsules.catalogue(), cfg())

    def test_a_release_catalogue_with_a_scope_exits_and_without_holds_no_dev_only(self):
        with self.assertRaises(SystemExit):
            self.slugs(False, set(GROUP4))
        self.assertEqual(self.slugs(False, None), REST)

    def test_slugs_asks_for_the_list_and_checks_the_answer(self):
        for answer, ok in ((["echo", "sh"], True), ("echo", False), ({"echo": 1}, False), (["echo", OTHER["slug"]], False)):
            with mock.patch.object(dev_scope, "nix_json", return_value=answer) as ask:
                if ok:
                    self.assertEqual(dev_scope.slugs("step", "selftest-dev"), {"echo", "sh"})
                    ask.assert_called_once_with("step", "selftest-dev.devCapsuleSlugs")
                else:
                    self.assertRaises(SystemExit, dev_scope.slugs, "step", "selftest-dev")

    def require(self, scope, farm, enabled=(), **store):
        with seal(True, set(scope)), tempfile.TemporaryDirectory() as top:
            for s in farm:
                os.mkdir(os.path.join(top, s))
            dev_scope.require(top, capsules.catalogue(), cfg(enabled, **store))

    def test_require_holds_the_farm_to_the_catalogue(self):
        self.require(GROUP4, REST | set(GROUP4))
        self.assertRaises(SystemExit, self.require, GROUP4, REST | set(GROUP4[1:]))
        self.assertRaises(SystemExit, self.require, GROUP4, REST | set(GROUP4) | {"cc-test"})

    def test_require_names_an_enabled_capsule_and_a_group_capsule_left_out(self):
        with self.assertRaisesRegex(SystemExit, "cc-test"):
            self.require(GROUP4, REST | set(GROUP4), ["nonos-capsule-cc-test"])
        with self.assertRaisesRegex(SystemExit, "std-tests"):
            self.require(GROUP4, REST | set(GROUP4), std_tests=True)
