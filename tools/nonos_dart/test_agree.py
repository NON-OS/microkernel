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
"""agree.py over a made snapshot header and made runtime bytes."""

import struct
import unittest

from nonos_dart import agree

VERSION = '3.14.3 (stable) (Tue Dec 8 00:01:08 2026 -0800) on "linux_x64"'
PRINTED = f"Dart SDK version: {VERSION}\n"
HASH = "6b959e9909a17b8e29b0663a6d99e646"
FEATURES = "product no-asan no-msan no-tsan x64 linux no-compressed-pointers"


def asm(hash_=HASH, features=FEATURES, magic=agree.MAGIC):
    data = magic + bytes(16) + hash_.encode() + features.encode() + b"\0"
    data += bytes(-len(data) % 8)
    quads = [f".quad 0x{struct.unpack('<Q', data[i:i + 8])[0]:016x}" for i in range(0, len(data), 8)]
    return "\n".join([".section .rodata", agree.LABEL] + quads + [".section .debug_info"])


def runtime(version=VERSION, hash_=HASH):
    return b"\0lib\0" + version.encode() + b"\0" + hash_.encode() + b"\0tail"


class Header(unittest.TestCase):
    def test_hash_and_features_are_read(self):
        self.assertEqual(agree.header(asm()), (HASH, FEATURES.split()))

    def test_no_label_or_magic_is_refused(self):
        self.assertRaises(ValueError, agree.header, asm().replace(agree.LABEL, "x:"))
        self.assertRaises(ValueError, agree.header, asm(magic=b"\0\0\0\0"))


class Problems(unittest.TestCase):
    def test_one_release_is_taken(self):
        self.assertEqual(agree.problems(PRINTED, runtime(), asm()), [])

    def test_another_version_is_refused(self):
        bad = agree.problems(PRINTED, runtime(version=VERSION.replace("3.14.3", "3.14.2")), asm())
        self.assertEqual(len(bad), 1)
        self.assertIn("the runtime holds", bad[0])

    def test_two_versions_in_the_runtime_are_refused(self):
        two = runtime() + VERSION.replace("3.14.3", "3.14.2").encode()
        self.assertEqual(len(agree.problems(PRINTED, two, asm())), 1)

    def test_no_printed_version_is_refused(self):
        self.assertEqual(agree.problems("gen_snapshot: no such option", runtime(), asm()),
                         ["gen_snapshot prints no version"])

    def test_a_snapshot_hash_the_runtime_lacks_is_refused(self):
        bad = agree.problems(PRINTED, runtime(hash_="0" * 32), asm())
        self.assertEqual(len(bad), 1)
        self.assertIn("not one the runtime holds", bad[0])

    def test_a_snapshot_hash_not_of_32_hex_digits_is_refused(self):
        odd = HASH.upper()
        bad = agree.problems(PRINTED, runtime(hash_=odd), asm(hash_=odd))
        self.assertEqual(bad, [f"the snapshot hash {odd} is not one the runtime holds"])

    def test_compressed_pointers_are_refused(self):
        bad = agree.problems(PRINTED, runtime(), asm(features=FEATURES.replace("no-compressed", "compressed")))
        self.assertEqual(bad, [f"the snapshot lacks the feature no-compressed-pointers: "
                               f"{FEATURES.replace('no-compressed', 'compressed')}"])

    def test_a_debug_snapshot_is_refused(self):
        bad = agree.problems(PRINTED, runtime(), asm(features=FEATURES.replace("product", "debug")))
        self.assertEqual(len(bad), 1)
        self.assertIn("product", bad[0])

    def test_a_snapshot_without_header_is_named(self):
        self.assertEqual(agree.problems(PRINTED, runtime(), "main:"), ["no _kDartSnapshotData in the assembly"])


if __name__ == "__main__":
    unittest.main()
