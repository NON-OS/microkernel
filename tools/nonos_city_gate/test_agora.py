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
"""The Agora gate reads the lines src/city/agora_lines.rs writes."""

import os
import unittest

from .agora import address, peers, said, visits

SOURCE = os.path.join(os.path.dirname(__file__), "../../userland/capsule_city/src/city/agora_lines.rs")
A, B, LOG_A = "1a" * 96, "2b" * 96, "3c" * 16
TEXT = (
    "[NONOS] boot\n"
    "[CITY-AGORA] not on the mixnet: no gateway\n"
    f"[CITY-AGORA] address {A}\n"
    f"[CITY-AGORA] peers {B[:16]}:{'0' * 32}\n"
    f"[CITY-AGORA] peers {B[:16]}:{LOG_A}\n"
    f"[CITY-AGORA] visit served peer {B[:16]} city {LOG_A} through record 57\n"
    f"[CITY-AGORA] visit made peer {B[:16]} city {LOG_A} through record 56\n"
)


class Lines(unittest.TestCase):
    def test_the_capsule_writes_what_is_read(self):
        with open(SOURCE) as f:
            src = f.read()
        for words in ("[CITY-AGORA] {what}", "address {}", "not on the mixnet: {why}", "peers {}",
                      '"{}:{}"', "visit {} peer {} city {} through record {through_seq}", '"served"', '"made"'):
            self.assertIn(words, src)

    def test_the_lines_read(self):
        self.assertEqual(len(said(TEXT)), 6)
        self.assertEqual(address(TEXT), A)
        self.assertEqual(peers(TEXT), {B[:16]: LOG_A})
        self.assertEqual(visits(TEXT, "served"), [{"peer": B[:16], "city": LOG_A, "through_record": 57}])
        self.assertEqual(visits(TEXT, "made")[0]["through_record"], 56)

    def test_nothing_yet(self):
        self.assertIsNone(address("[CITY-AGORA] not on the mixnet: no gateway\n"))
        self.assertIsNone(address(f"[CITY-AGORA] address {A[:-2]}\n"))
        self.assertEqual(peers("[CITY-AGORA] peers\n"), {})
        self.assertEqual(visits(TEXT, "refused"), [])


if __name__ == "__main__":
    unittest.main()
