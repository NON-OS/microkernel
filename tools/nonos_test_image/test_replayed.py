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

"""Rows of the registry held to the serial span they are judged on: each
log in replay/ is the span of the row it is named after, which its pass
list accepts whole, and refuses with any one of its lines gone or with a
failure line added."""

import unittest
from pathlib import Path

from nonos_test_image.judge import verdict
from nonos_test_image.rows import load

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FAILURES = ("[APP-FAIL] Wallet: exited 1", "thread 'main' panicked at src/main.rs:3:5")


def span(path):
    return [l for l in path.read_text().splitlines() if l and not l.startswith("#")]


class Replayed(unittest.TestCase):
    def setUp(self):
        rows, _ = load(ROOT, (HERE / "rows.toml").read_text())
        self.rows = {r.id: r for r in rows}
        self.logs = sorted((HERE / "replay").glob("*.serial"))

    def test_every_log_is_the_span_of_a_row_that_passes_on_it(self):
        self.assertTrue(self.logs)
        for log in self.logs:
            row = self.rows.get(log.stem)
            self.assertIsNotNone(row, f"{log.name} names no row of rows.toml")
            self.assertEqual(verdict(row.judge, "\n".join(span(log))), (True, ""), log.name)

    def test_a_row_fails_when_any_line_of_its_span_is_missing(self):
        for log in self.logs:
            lines, row = span(log), self.rows[log.stem]
            for i, gone in enumerate(lines):
                if gone.startswith(("[SETUP-WIZARD]", "[SPAWN]")):
                    continue
                ok, why = verdict(row.judge, "\n".join(lines[:i] + lines[i + 1:]))
                self.assertFalse(ok, f"{log.name} passes without {gone!r}")
                self.assertIn("was not printed", why)

    def test_a_row_fails_when_its_span_holds_a_failure(self):
        for log in self.logs:
            for bad in FAILURES:
                ok, _ = verdict(self.rows[log.stem].judge, "\n".join(span(log) + [bad]))
                self.assertFalse(ok, f"{log.name} passes with {bad!r}")


if __name__ == "__main__":
    unittest.main()
