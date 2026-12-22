#!/usr/bin/env python3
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
"""A name a capsule's code uses is a peer it needs; a name only a comment
uses is none (ipc_peers.py file_literals)."""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from ipc_peers import file_literals  # noqa: E402

SOURCE = b"""//! Answers "app.terminal" and "app.browser".
/// Run `b"tool.tokei"` for one.
/* "net.dns" in a block
 * "net.sockets" on its next line */
fn f() {
    let a = b"vfs_pool"; // "power" after code is kept with it
    let url = "https://example.invalid/x"; let b = "net.anon";
}
"""


class Comments(unittest.TestCase):
    def setUp(self):
        fd, self.path = tempfile.mkstemp(suffix=".rs")
        with os.fdopen(fd, "wb") as f:
            f.write(SOURCE)

    def tearDown(self):
        os.unlink(self.path)

    def test_a_name_only_a_comment_uses_is_no_peer(self):
        found = file_literals(self.path, set())
        for name in ("app.terminal", "app.browser", "tool.tokei", "net.dns", "net.sockets"):
            self.assertNotIn(name, found)

    def test_a_name_the_code_uses_is_a_peer(self):
        found = file_literals(self.path, set())
        for name in ("vfs_pool", "power", "net.anon"):
            self.assertIn(name, found)


if __name__ == "__main__":
    unittest.main()
