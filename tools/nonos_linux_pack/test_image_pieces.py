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
"""Files cut into pieces across members, and the listed package cut with its
the member of program first: the record the device reads (tarpiece.py, as
install/tar_piece.rs), cuts that put the whole back byte for byte, members
that each make one pack, the image version and catalogue entry they need,
and the pack size the builder of the device gives a member with a piece."""

import io
import shutil
import tarfile
import unittest
from unittest import mock

from nonos_market_catalogue import pack_size, tarpiece
from nonos_market_catalogue.tarwalk import files, walk

from . import image_entry, image_format, image_members, image_pieces, image_split, image_vector
from .image_hash import digest

PAGE = pack_size.PAGE
ID = bytes(range(16))


def small_room(name_len: int) -> int:
    return 3 * PAGE


def small():
    """A member holds 8 pages of tar and a piece is 3 pages, so cuts show
    on small files; the sizes themselves are held at full size below."""
    return mock.patch.multiple(image_split, PART_RAW=8 * PAGE), mock.patch.object(image_pieces, "room", small_room)


def cut_small(tar: bytes, held: bool = False, program: bytes = None) -> list:
    raw, room = small()
    with raw, room:
        return image_split.split(tar, held, program)


def body(n: int) -> bytes:
    return bytes((i * 7 + i // PAGE) % 251 for i in range(n))


class Record(unittest.TestCase):
    def test_a_piece_record_reads_back_whole(self):
        p = tarpiece.Piece(1, 3, 67108864, 150077440, ID)
        self.assertEqual(tarpiece.read(tarpiece.value(p)), p)

    def test_a_record_that_does_not_read_whole_is_none(self):
        hexed = ID.hex()
        for bad in ["1 3 4096 8192", f"1 3 4096 8192 {hexed} 7", f"1  3 4096 8192 {hexed}",
                    f"01 3 4096 8192 {hexed}", f"1 70000 4096 8192 {hexed}", f"1 3 -4096 8192 {hexed}",
                    f"1 3 4096 18446744073709551616 {hexed}", f"1 3 4096 8192 {hexed.upper()}",
                    f"1 3 4096 8192 {hexed[:30]}"]:
            self.assertIsNone(tarpiece.read(bad.encode()), bad)


class Cut(unittest.TestCase):
    def test_a_file_no_member_holds_comes_back_whole_from_its_pieces(self):
        whole = body(10 * PAGE + 123)
        name = "usr/lib/" + "long-" * 30 + "libhuge.so"
        tar = image_vector.tar({name: whole, "usr/lib/small": b"s" * 100})
        parts = cut_small(tar)
        for p in parts:
            named = [e.name for e in files(p) if e.piece is not None]
            self.assertEqual(len(named), len(set(named)), "one piece of a file a member")
        got = [e for p in parts for e in files(p)]
        pieces = [e for e in got if e.piece is not None]
        self.assertEqual(len(pieces), 4)
        self.assertEqual([e.name for e in pieces], [name.encode()] * 4, "the pax path names each")
        self.assertEqual(b"".join(e.body for e in pieces), whole)
        for n, e in enumerate(pieces):
            self.assertEqual((e.piece.number, e.piece.count, e.piece.at), (n, 4, n * 3 * PAGE))
            self.assertEqual((e.piece.whole, e.piece.id), (len(whole), digest(whole)[:16]))
        self.assertEqual([e.name for e in got if e.piece is None], [b"usr/lib/small"])
        for p in parts:
            self.assertEqual(len(p) % 512, 0)
            self.assertTrue(image_split.fits(p, False))

    def test_a_piece_header_is_a_tar_header_python_reads(self):
        with mock.patch.object(image_pieces, "room", small_room):
            entries = image_pieces.cut(b"usr/lib/x", body(5 * PAGE))
        with tarfile.open(fileobj=io.BytesIO(b"".join(entries) + bytes(1024))) as t:
            members = t.getmembers()
        self.assertEqual([m.name for m in members], ["usr/lib/x", "usr/lib/x"])
        self.assertEqual([m.size for m in members], [3 * PAGE, 2 * PAGE])
        self.assertEqual(members[0].pax_headers[tarpiece.KEY.decode()].split()[:3], ["0", "2", "0"])

    def test_a_file_one_piece_would_hold_is_no_cut(self):
        with mock.patch.object(image_pieces, "room", small_room):
            with self.assertRaises(ValueError):
                image_pieces.cut(b"usr/lib/x", body(2 * PAGE))

    def test_a_piece_and_its_pack_head_make_one_pack(self):
        name = b"usr/lib/libLLVM-17.so"
        n = image_pieces.room(len(name))
        self.assertEqual(n % PAGE, 0)
        def pack(k: int) -> int:
            return pack_size.up(64 + 48 + len(name) + 16 * (k // PAGE) + 48, 4096) + k

        self.assertLessEqual(pack(n), pack_size.MAX_PACK)
        self.assertGreater(pack(n + PAGE), pack_size.MAX_PACK, "no page more fits")

    @unittest.skipUnless(shutil.which("b3sum"), "a 70 MiB digest wants b3sum")
    def test_at_full_size_every_member_is_one_pack(self):
        whole = body(70 << 20)
        parts = image_split.split(image_vector.tar({"usr/lib/libhuge.so": whole}), held=False)
        self.assertEqual(len(parts), 2)
        for p in parts:
            self.assertLessEqual(pack_size.pack_len(p), pack_size.MAX_PACK)
        self.assertEqual(b"".join(e.body for p in parts for e in files(p)), whole)


class Listed(unittest.TestCase):
    def tar(self) -> bytes:
        elf = b"\x7fELF" + body(2 * PAGE)
        return image_vector.tar({"usr/bin/go": elf, "usr/lib/go/a": body(5 * PAGE), "usr/lib/go/b": body(5 * PAGE)})

    def test_the_member_carrying_the_program_goes_first(self):
        parts = cut_small(self.tar(), held=True, program=b"usr/bin/go")
        self.assertGreater(len(parts), 1)
        self.assertIn(b"usr/bin/go", [e.name for e in files(parts[0])])
        names = sorted(e.name for p in parts for e in walk(p))
        self.assertEqual(names, sorted(e.name for e in walk(self.tar())), "every entry once")

    def test_a_cut_listed_package_names_its_program_whole(self):
        with self.assertRaises(ValueError):
            cut_small(self.tar(), held=True)
        with self.assertRaises(ValueError):
            cut_small(self.tar(), held=True, program=b"usr/bin/missing")
        huge = image_vector.tar({"usr/bin/go": b"\x7fELF" + body(40 * PAGE)})
        with self.assertRaises(ValueError):
            cut_small(huge, held=True, program=b"usr/bin/go")


class Version(unittest.TestCase):
    def test_an_image_with_a_piece_is_version_2_and_says_so_in_its_entry(self):
        tar = image_vector.tar({"usr/lib/libhuge.so": body(10 * PAGE)})
        raw, room = small()
        with raw, room:
            parts = image_members.members([("demo", image_vector.tar({"usr/bin/demo": b"#!/bin/sh\n"})), ("libhuge", tar)])
        self.assertEqual(image_members.version(parts), image_format.VERSION_PIECES)
        image = image_format.build(parts, image_members.version(parts))
        self.assertEqual(image[8:10], b"\x02\x00")
        self.assertEqual([p.name for p in parts], [b"demo", b"libhuge", b"libhuge.p2", b"libhuge.p3", b"libhuge.p4"])
        built = {"measurement": bytes(32), "packages": [("demo", "1"), ("libhuge", "1")], "image": image, "list": b"",
                 "members": parts, "version": image_format.VERSION_PIECES}
        e = image_entry.entry("demo", built, "mirror:80", 4 << 20)
        self.assertEqual((e["format"], e["image_version"]), (image_entry.FORMAT_PIECES, 2))

    def test_an_image_with_no_piece_is_the_version_1_it_was(self):
        parts = image_members.members(image_vector.packages())
        self.assertEqual(image_members.version(parts), image_format.VERSION)
        self.assertEqual(image_format.build(parts), image_format.build(parts, image_format.VERSION))
        with self.assertRaises(ValueError):
            image_format.build(parts, 3)


class PackSize(unittest.TestCase):
    def test_a_piece_takes_a_record_and_no_trailer_even_held(self):
        with mock.patch.object(image_pieces, "room", small_room):
            entries = image_pieces.cut(b"usr/lib/libx.so", b"\x7fELF" + body(5 * PAGE))
        member = entries[0] + bytes(1024)
        sizes = pack_size.sizes(member)
        self.assertEqual(sizes, {b"usr/lib/libx.so": 3 * PAGE}, "no trailer beside a piece")
        self.assertEqual(pack_size.sizes(member, held=True), sizes, "a piece is packed when held")
        head = pack_size.up(64 + 48 + len(b"usr/lib/libx.so") + 3 * 16 + pack_size.PIECE_LEN, 4096)
        self.assertEqual(pack_size.pack_len(member), head + 3 * PAGE)
