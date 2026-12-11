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
"""A piece of a larger file as the tar of an image member carries it, read as
install/tar_piece.rs reads it and written for it: the pax record
`NONOS.piece=<number> <count> <at> <whole> <digest>`, the digest the first
16 bytes of the BLAKE3 of the whole as 32 lower-case hex digits."""

import re
from typing import NamedTuple

KEY = b"NONOS.piece"
_DECIMAL = re.compile(rb"0|[1-9][0-9]*")
_HEX = re.compile(rb"[0-9a-f]{32}")


class Piece(NamedTuple):
    number: int
    count: int
    at: int
    whole: int
    id: bytes


def read(value: bytes):
    """The piece `value` says, or None for one that does not read whole."""
    words = value.split(b" ")
    if len(words) != 5 or not all(_DECIMAL.fullmatch(w) for w in words[:4]) or not _HEX.fullmatch(words[4]):
        return None
    number, count, at, whole = (int(w) for w in words[:4])
    if max(number, count) > 0xFFFF or max(at, whole) >= 1 << 64:
        return None
    return Piece(number, count, at, whole, bytes.fromhex(words[4].decode()))


def value(p: Piece) -> bytes:
    return b"%d %d %d %d %s" % (p.number, p.count, p.at, p.whole, p.id.hex().encode())
