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
"""The libc-test cases known to fail on NONOS (build-libc-test.sh, printed as
KNOWN with their reason): each names why, and each reason is one the C
library states, so a case is never listed only to pass a run."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BUILD = ROOT / "userland/nonos_musl/test/build-libc-test.sh"
MAPPING = ROOT / "userland/nonos_musl/docs/mapping.md"


def known():
    text = BUILD.read_text()
    block = text[text.index("<<'KNOWN'\n") + len("<<'KNOWN'\n"):text.index("\nKNOWN\n")]
    return dict(re.match(r"(\S+)\s+(.+)", line).groups() for line in block.splitlines())


class Known(unittest.TestCase):
    def test_each_known_case_says_why(self):
        for name, why in known().items():
            with self.subTest(name):
                self.assertRegex(name, r"^(functional|regression|math|nonos)/\w+$")
                self.assertGreater(len(why.split()), 4, why)

    def test_the_sysv_ipc_cases_are_the_refusal_the_c_library_states(self):
        row = next(l for l in MAPPING.read_text().splitlines() if l.startswith("| SysV IPC"))
        self.assertIn("| ENOSYS |", row)
        for name, call in (("functional/ipc_msg", "msgget"), ("functional/ipc_sem", "semget"),
                           ("functional/ipc_shm", "shmget")):
            with self.subTest(name):
                self.assertIn(call, row)
                self.assertIn(f"{call} is ENOSYS", known()[name])


if __name__ == "__main__":
    unittest.main()
