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
"""PV4 on small generated images: noise passes, text and canaries fail."""

import argparse
import contextlib
import io
import os
import random
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from nonos_privacy import at_rest  # noqa: E402
from nonos_privacy.at_rest_scan import entropy  # noqa: E402

BLOCK = 4096
TEXT = (b"The quick brown fox jumps over the lazy dog. " * 100)[:BLOCK]


def noise(n, seed=7):
    return random.Random(seed).randbytes(n)


class AtRest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.image = os.path.join(self.dir.name, "disk.img")

    def pv4(self, data, *argv):
        with open(self.image, "wb") as f:
            f.write(data)
        ap = argparse.ArgumentParser()
        at_rest.add(ap.add_subparsers())
        args = ap.parse_args(["pv4", self.image, *argv])
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = args.func(args)
        return code, out.getvalue()

    def test_entropy(self):
        self.assertEqual(entropy(bytes(range(256)) * 16), 8.0)
        self.assertEqual(entropy(b"a" * 100), 0.0)

    def test_random_data_passes(self):
        code, out = self.pv4(noise(64 * BLOCK), "--canary", "hunter2 session marker")
        self.assertEqual(code, 0, out)
        self.assertIn("64 measured, 0 below 7.5", out)
        self.assertEqual(out.count("bits/byte at byte"), 10)

    def test_a_block_of_text_fails(self):
        data = bytearray(noise(64 * BLOCK))
        data[5 * BLOCK:6 * BLOCK] = TEXT
        code, out = self.pv4(bytes(data))
        self.assertEqual(code, 1, out)
        self.assertIn("LOW ", out)
        self.assertIn(f"at byte {5 * BLOCK} (LBA 40)", out)
        self.assertIn("1 below 7.5 bits/byte (1.56%)", out)
        self.assertEqual(self.pv4(bytes(data), "--max-low", "0.02")[0], 0)

    def test_utf16_canary_fails_anywhere(self):
        data = bytearray(noise(16 * BLOCK))
        mark = "pv4-canary-41".encode("utf-16-le")
        data[3 * BLOCK + 100:3 * BLOCK + 100 + len(mark)] = mark
        code, out = self.pv4(bytes(data), "--canary", "pv4-canary-41", "--to-lba", "7")
        self.assertEqual(code, 1, out)
        self.assertIn(f"canary 'pv4-canary-41' in utf-16le at byte {3 * BLOCK + 100}", out)
        self.assertIn("1 canary hits", out)

    def test_canary_across_a_chunk_boundary(self):
        data = bytearray(noise(2 << 20))
        at = (1 << 20) - 3
        data[at:at + 9] = b"crossover"
        code, out = self.pv4(bytes(data), "--canary", "crossover")
        self.assertEqual(code, 1, out)
        self.assertIn(f"in utf-8 at byte {at}", out)

    def test_zero_blocks_are_skipped_and_counted(self):
        data = noise(8 * BLOCK) + bytes(8 * BLOCK)
        code, out = self.pv4(data)
        self.assertEqual(code, 0, out)
        self.assertIn("16 blocks, 8 zero (skipped)", out)
        self.assertEqual(self.pv4(bytes(4 * BLOCK))[0], 1)

    def test_plain_range_is_excluded(self):
        data = TEXT + noise(15 * BLOCK)
        self.assertEqual(self.pv4(data)[0], 1)
        code, out = self.pv4(data, "--plain-range", "0:7")
        self.assertEqual(code, 0, out)
        self.assertIn("1 plain by design, 15 measured", out)

    def test_partly_plain_block_is_measured_on_the_rest(self):
        data = TEXT[:2048] + noise(2048) + noise(7 * BLOCK, 9)
        code, out = self.pv4(data, "--plain-range", "0:3")
        self.assertEqual(code, 0, out)
        self.assertIn("8 measured", out)

    def test_bad_input_exits_2(self):
        code, out = self.pv4(noise(4 * BLOCK), "--to-lba", "99")
        self.assertEqual(code, 2)
        self.assertIn("not inside the image", out)
        os.remove(self.image)
        args = argparse.Namespace(image=self.image, from_lba=0, to_lba=None, plain_range=[], canary=[],
                                  min_bits=7.5, max_low=0.0)
        with contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(at_rest.run(args), 2)
        self.assertIn("cannot read input", err.getvalue())


if __name__ == "__main__":
    unittest.main()
