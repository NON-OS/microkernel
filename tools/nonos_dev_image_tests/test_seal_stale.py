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

"""A release seal lists every program the committed trust set no longer proves
(tools/nonos_seal/stale.py) before it writes anything, and stops there unless
the owner named that exact list; a development seal never asks."""

import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import capsules, enrolled, stale  # noqa: E402

LIST = ["proof-io: built bytes differ: enrolled 73f02b9d3199aeba, built 0000000000000000",
        "linux-userland-qwenchat: built bytes differ: enrolled 1a8b04eb3265011d, built 1111111111111111"]


class ReleaseSealStale(unittest.TestCase):
    def setUp(self):
        self.old = os.getcwd()
        self.dir = tempfile.TemporaryDirectory()
        os.chdir(self.dir.name)
        Path("nonos-data/trust").mkdir(parents=True)
        Path("nonos-data/trust/COMMIT").write_text("recorded\n")

    def tearDown(self):
        os.chdir(self.old)
        self.dir.cleanup()

    def seal(self, release, listed, environ=None):
        tools = mock.Mock(sign="capsule-sign")
        asked = mock.Mock(return_value=listed)
        with mock.patch.multiple(capsules, DEVELOPMENT=not release, ATTR="x", SCOPE=None if release else set()), \
                mock.patch.object(enrolled, "nix_build", return_value="/built"), \
                mock.patch.object(enrolled, "unchanged_since", return_value=False), \
                mock.patch.object(capsules, "enrolled", return_value=True), \
                mock.patch.object(capsules, "specs", return_value=[]), \
                mock.patch.object(capsules, "catalogue", return_value=[]), \
                mock.patch.object(stale, "stale", asked), \
                mock.patch.dict(os.environ, environ or {}):
            if environ is None:
                os.environ.pop(stale.ACK, None)
            return enrolled.current_capsules("step", tools, release), asked

    def test_a_release_stops_with_the_whole_list_before_writing(self):
        with self.assertRaises(SystemExit) as stop:
            self.seal(True, LIST)
        for line in LIST + [stale.digest(LIST), stale.ACK]:
            self.assertIn(line, str(stop.exception))
        self.assertEqual(Path("nonos-data/trust/COMMIT").read_text(), "recorded\n")

    def test_another_list_named_does_not_let_it_through(self):
        with self.assertRaises(SystemExit):
            self.seal(True, LIST, {stale.ACK: stale.digest(LIST[:1])})

    def test_the_list_named_by_its_digest_goes_on(self):
        got, asked = self.seal(True, LIST, {stale.ACK: stale.digest(LIST)})
        self.assertEqual(got, ("/built", True))
        asked.assert_called_once_with("capsule-sign", "/built", [])

    def test_an_empty_list_goes_on(self):
        self.assertEqual(self.seal(True, [])[0], ("/built", True))

    def test_a_seal_without_release_never_asks(self):
        got, asked = self.seal(False, LIST)
        self.assertEqual(got, ("/built", True))
        asked.assert_not_called()


if __name__ == "__main__":
    unittest.main()
