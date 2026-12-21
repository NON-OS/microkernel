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
"""The at-rest search over a disk file made here: a needle inside the
volume span is found wherever it lies, across a piece boundary too, and one
outside it is not. Nothing here boots."""

import tempfile
import unittest
from pathlib import Path
from unittest import mock

from nonos_cut_boot import at_rest

NEEDLE = b"records-probe"


def disk(size, puts):
    f = tempfile.NamedTemporaryFile(delete=False)
    raw = bytearray(size)
    for at, data in puts:
        raw[at:at + len(data)] = data
    f.write(raw)
    f.close()
    return Path(f.name)


class AtRest(unittest.TestCase):
    def test_the_volume_line_gives_its_span(self):
        text = "x [DATA] volume open: 4194304 sectors at LBA 262144\n"
        self.assertEqual(at_rest.volume_span(text), (262144, 4194304))
        self.assertIsNone(at_rest.volume_span("[DATA] live boot: in memory"))

    def test_a_name_outside_the_span_is_not_counted(self):
        d = disk(64 * 512, [(100, NEEDLE), (40 * 512, b"\x01" * 512)])
        found, nonzero = at_rest.search(d, (32, 16), [NEEDLE])
        self.assertEqual(found, {})
        self.assertEqual(nonzero, 512)

    def test_a_name_inside_the_span_is_found_where_it_lies(self):
        d = disk(64 * 512, [(40 * 512 + 7, NEEDLE)])
        found, _ = at_rest.search(d, (32, 16), [NEEDLE])
        self.assertEqual(found, {NEEDLE: 40 * 512 + 7})

    def test_a_name_across_two_pieces_is_found(self):
        d = disk(64 * 512, [(36 * 512 - 5, NEEDLE)])
        with mock.patch.object(at_rest, "PIECE", 4 * 512):
            found, _ = at_rest.search(d, (32, 16), [NEEDLE])
        self.assertEqual(found, {NEEDLE: 36 * 512 - 5})

    def test_a_span_past_the_disk_is_refused(self):
        d = disk(8 * 512, [])
        with self.assertRaises(ValueError):
            at_rest.search(d, (4, 16), [NEEDLE])


if __name__ == "__main__":
    unittest.main()
