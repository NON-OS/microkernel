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
"""A file too large for any member cut into pieces (userland/nonos_linux_pack
version 3): each piece a tar file entry of its own, after a pax record that
gives its path and `NONOS.piece` (tarpiece.py), sized so a member holding it
alone makes one pack. Every piece but the last is whole pages, so a page of
the whole is a page of one piece, and each names the whole by its length and
digest. The device places pieces only from an image that declares them
(image_format.VERSION_PIECES)."""

from nonos_market_catalogue import pack_size, tarpiece
from nonos_market_catalogue.pack_size import DATA_ALIGN, DIGEST_LEN, ENTRY_LEN, HEADER_LEN, MAX_PACK, PAGE
from nonos_market_catalogue.pack_size import PIECE_LEN, up

from .image_hash import digest

BLOCK = 512
# nonos_linux_pack piece.rs: a piece number and count are u16.
MAX_COUNT = 0xFFFF


def room(name_len: int) -> int:
    """The longest piece, in whole pages, a member holding only it packs:
    the head of the pack (one entry, its name, a digest a page and one piece
    record) and the piece within MAX_PACK."""
    n = MAX_PACK // PAGE * PAGE
    while n > 0:
        head = HEADER_LEN + ENTRY_LEN + name_len + DIGEST_LEN * (n // PAGE) + PIECE_LEN
        if up(head, DATA_ALIGN) + n <= MAX_PACK:
            return n
        n -= PAGE
    raise ValueError("no piece fits a pack")


def header(name: bytes, size: int, flag: bytes) -> bytes:
    """A ustar header with no times and no owners, its checksum set."""
    h = bytearray(BLOCK)
    h[0:len(name[:100])] = name[:100]
    h[100:108], h[108:116], h[116:124] = b"0000644\0", b"0000000\0", b"0000000\0"
    h[124:136], h[136:148] = b"%011o\0" % size, b"00000000000\0"
    h[148:156], h[156:157] = b" " * 8, flag
    h[257:265] = b"ustar\x0000"
    h[148:156] = b"%06o\0 " % sum(h)
    return bytes(h)


def record(key: bytes, value: bytes) -> bytes:
    """One pax record, its length counting itself."""
    body = len(key) + len(value) + 3
    n = next(n for n in range(body + 1, body + 22) if len(str(n)) + body == n)
    return b"%d %s=%s\n" % (n, key, value)


def padded(b: bytes) -> bytes:
    return b + bytes(-len(b) % BLOCK)


def cut(name: bytes, body: bytes) -> list:
    """`body`, the file at `name`, as its pieces' tar entries, in order."""
    size = room(len(name))
    count = -(-len(body) // size)
    if not 2 <= count <= MAX_COUNT:
        raise ValueError(f"{name.decode(errors='replace')}: {count} pieces, where a file is cut into 2 to {MAX_COUNT}")
    whole = digest(body)[:16]
    out = []
    for n in range(count):
        at = n * size
        piece = body[at:at + size]
        p = tarpiece.Piece(n, count, at, len(body), whole)
        rec = record(b"path", name) + record(tarpiece.KEY, tarpiece.value(p))
        out.append(header(b"././@PaxHeader", len(rec), b"x") + padded(rec) + header(name, len(piece), b"0")
                   + padded(piece))
    return out


def fits_alone(entry: bytes, part_raw: int) -> bool:
    """Whether a member holding only `entry`, with its end, is one pack."""
    end = entry + bytes(2 * BLOCK)
    return len(end) <= part_raw and pack_size.pack_len(end) <= MAX_PACK
