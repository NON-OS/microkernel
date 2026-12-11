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

"""The tar cut of a package into members the device can land: each member
files make one pack (userland/nonos_linux_pack MAX_PACK) and its tar stays
within PART_RAW, so the install role decompresses and packs it inside its
heap. A cut falls only between entries, and an entry keeps the pax or
long-name records before it, so every member is the bytes of the package
in its own order, and the device reads each as it reads the package. A
file no member holds is cut into pieces (image_pieces.py), each one an
entry of its own.

The listed package is cut too when it needs more than one pack: the member
carrying its program goes first, as the listed one the device places under
the listing name, and the rest follow as its other parts."""

from nonos_market_catalogue import pack_size, tarwalk

from . import image_pieces

BLOCK = 512
END = b"\0" * (2 * BLOCK)
# The tar of the most one member holds: what the device inflates one package to
# today (capsule_linux install/unpacked.rs MAX_INFLATED).
PART_RAW = 128 << 20
# Records that belong to the entry after them: pax, GNU long name and link.
CARRIED = (0x78, 0x67, 0x4C, 0x4B)


def entries(tar: bytes) -> list:
    """The bytes of each entry with the records before it, in archive order;
    ValueError for a tar the walk would stop in."""
    out, at, start = [], 0, None
    while at + BLOCK <= len(tar):
        head = tar[at:at + BLOCK]
        if head.count(0) == BLOCK:
            at += BLOCK
            continue
        field = head[124:136].split(b"\0")[0].strip()
        if not field or any(c not in b"01234567" for c in field):
            raise ValueError("a tar size that is not octal")
        size = int(field, 8)
        end = at + BLOCK + -(-size // BLOCK) * BLOCK
        if end > len(tar):
            raise ValueError("a tar entry runs past the end")
        start = at if start is None else start
        if head[156] not in CARRIED:
            out.append(tar[start:end])
            start = None
        at = end
    if start is not None:
        raise ValueError("a tar ends in a record with no entry after it")
    return out


def fits(tar: bytes, held: bool) -> bool:
    return pack_size.pack_len(tar, held) <= pack_size.MAX_PACK


def units(tar: bytes) -> list:
    """Each entry, or its pieces when no member holds it alone, with the
    name a piece is of (None for an entry whole)."""
    out = []
    for e in entries(tar):
        if image_pieces.fits_alone(e, PART_RAW):
            out.append((e, None))
            continue
        found = tarwalk.walk(e + END)
        if len(found) != 1 or found[0].kind != "file":
            raise ValueError("one of its entries is larger than a member holds and is no file")
        out.extend((p, found[0].name) for p in image_pieces.cut(found[0].name, found[0].body))
    return out


def greedy(units_of: list, held: bool) -> list:
    """`units_of` in order, as few member tars as hold them, each ending in
    two zero blocks. Two pieces of one file never share a member: a member
    holds one file at a name, as the device packs it."""
    parts, cur, named = [], b"", set()
    for e, piece_of in units_of:
        grown = cur + e
        if cur and (len(grown) + len(END) > PART_RAW or not fits(grown + END, held) or piece_of in named):
            parts.append(cur + END)
            grown, named = e, set()
        cur = grown
        if piece_of is not None:
            named.add(piece_of)
    return parts + [cur + END]


def split(tar: bytes, held: bool, program: bytes = None) -> list:
    """The tar whole when one member holds it, else member tars that each
    end in two zero blocks.
    `held` says the package is the listed one, whose programs land beside
    the pack of the member that carries `program`, its path in the package;
    that member comes first. ValueError when the listed package needs more
    than one member and names no program, or its program is cut."""
    if fits(tar, held) and len(tar) <= PART_RAW:
        # Uncut, a package is its own tar, the bytes the device reads today.
        return [tar]
    # Cut, only the listed member holds its programs beside its pack, and
    # which that is is known once cut: every member is cut as one that
    # packs its programs, which holds no less.
    parts = greedy(units(tar), False)
    if not held:
        return parts
    if program is None:
        raise ValueError("the listed package needs more than one pack, and names no program to place first")
    carries = [i for i, p in enumerate(parts) if any(e.name == program and e.piece is None for e in tarwalk.files(p))]
    if len(carries) != 1:
        raise ValueError(f"its program {program.decode(errors='replace')} is not in one member whole")
    first = carries[0]
    return [parts[first]] + parts[:first] + parts[first + 1:]


def names(package: str, count: int) -> list:
    """`package`, then `package.p2`, `package.p3`... for its further parts."""
    return [package] + [f"{package}.p{i}" for i in range(2, count + 1)]
