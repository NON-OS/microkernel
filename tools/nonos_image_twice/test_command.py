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
"""The make line nonos-image-twice runs: the plain build, and the same build
inside a network namespace of its own when --no-network asks for it."""

import importlib.machinery
import importlib.util
import unittest
from pathlib import Path
from unittest import mock

TOOL = Path(__file__).resolve().parent.parent / "nonos-image-twice"


def load():
    loader = importlib.machinery.SourceFileLoader("image_twice", str(TOOL))
    spec = importlib.util.spec_from_loader("image_twice", loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


class CommandTests(unittest.TestCase):
    def setUp(self):
        self.tool = load()

    def test_the_plain_build_is_make_alone(self):
        self.assertEqual(self.tool.command("city"), ["make", "dev-image", "PROFILE=city"])

    def test_root_builds_in_a_network_namespace(self):
        with mock.patch("os.geteuid", return_value=0):
            self.assertEqual(self.tool.command("city", True)[:2], ["unshare", "-n"])

    def test_a_user_gets_a_user_namespace_too(self):
        with mock.patch("os.geteuid", return_value=1000):
            self.assertEqual(self.tool.command("city", True), ["unshare", "-rn", "make", "dev-image", "PROFILE=city"])

    def test_the_flag_reaches_each_build(self):
        with mock.patch.object(self.tool, "build", return_value=Path("/nonexistent")) as build, \
                mock.patch("shutil.copyfile", return_value=Path("/nonexistent")), \
                mock.patch.object(self.tool, "key_hashes", return_value={}), \
                mock.patch.object(self.tool, "compare", return_value=0):
            self.tool.main(["--no-network"])
        self.assertEqual([c.args for c in build.call_args_list], [("city", True), ("city", True)])


if __name__ == "__main__":
    unittest.main()
