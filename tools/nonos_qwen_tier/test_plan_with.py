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
"""Every pinned name is one the data volume keeps, with its record and its
mark, and each is downloaded by the name its publisher gives it."""

import os
import tempfile
import unittest

from .plan import PLAIN, command, volume_sectors


class PlanWith(unittest.TestCase):
    """A file laid beside those of a tier: imported after them, and counted in
    the volume the plan sizes."""

    def test_an_extra_file_is_imported_after_the_tier_and_sized(self):
        with tempfile.TemporaryDirectory() as d:
            extra = os.path.join(d, "tide-fitted-ab")
            with open(extra, "wb") as f:
                f.write(b"\0" * (3 * PLAIN))
            files = [("m.gguf", 10 * PLAIN, "00")]
            cmd = command(files, "/models", "/disk.img", True, [extra])
            imports = [cmd[i + 1] for i, x in enumerate(cmd) if x == "--import"]
            self.assertEqual(imports, ["/models/m.gguf", extra])
            at = cmd.index("--volume-sectors") + 1
            self.assertEqual(int(cmd[at]), volume_sectors([10 * PLAIN, 3 * PLAIN]))
            self.assertEqual(cmd[-1], "--fresh")
            bare = command(files, "/models", "/disk.img", False)
            self.assertNotIn(extra, bare)
            self.assertEqual(int(bare[at]), volume_sectors([10 * PLAIN]))


if __name__ == "__main__":
    unittest.main()
