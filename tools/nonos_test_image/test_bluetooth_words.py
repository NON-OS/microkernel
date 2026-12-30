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

"""Each words the bluetooth-none row takes for a machine with no controller
are words Settings prints (userland/capsule_settings): the row still asked
for "No Bluetooth controller found" after Settings came to say "No Bluetooth
hardware found", and failed on a page that said it plainly."""

import re
import unittest
from pathlib import Path

from .rows import load

ROOT = Path(__file__).resolve().parents[2]
SETTINGS = ROOT / "userland" / "capsule_settings" / "src"


def said_by_settings():
    """Every string literal of the Settings sources."""
    out = set()
    for path in SETTINGS.rglob("*.rs"):
        out.update(re.findall(r'"((?:[^"\\]|\\.)*)"', path.read_text()))
    return out


class BluetoothWords(unittest.TestCase):
    def test_every_words_the_row_takes_are_printed(self):
        rows, _ = load(ROOT, (ROOT / "tools" / "nonos_test_image" / "rows.toml").read_text())
        (row,) = [r for r in rows if r.id == "bluetooth-none"]
        (pattern,) = [j[len("regex:"):] for j in row.judge if j.startswith("regex:")]
        group = re.search(r"Bluetooth: \(([^)]*)\)", pattern)
        self.assertIsNotNone(group, pattern)
        said = said_by_settings()
        for words in group.group(1).split("|"):
            self.assertIn(words, said, f"{words!r} is not printed by Settings")


if __name__ == "__main__":
    unittest.main()
