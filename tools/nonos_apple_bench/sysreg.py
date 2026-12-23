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
"""Accesses to Apple system registers, made harmless in an image.

A guest under Hypervisor.framework takes an undefined instruction exception
on an implementation-defined register (op0 3, CRn 11 or 15). A read becomes
MOV Xt, #0 and a write NOP. No match is an error: a range that names the
wrong bytes would otherwise pass as an image with nothing to patch.
"""

import struct

NOP = 0xD503201F
MOVZ_X0 = 0xD2800000
MRS, MSR = 0xD5300000, 0xD5100000
CLASS = 0xFFF00000


class PatchError(ValueError):
    """The range holds nothing to patch, or is no range of the image."""


def replacement(word):
    """The word that stands in for `word`, or None when it is left alone."""
    kind = word & CLASS
    if kind not in (MRS, MSR) or not word >> 19 & 1 or word >> 12 & 0xF not in (11, 15):
        return None
    return MOVZ_X0 | word & 0x1F if kind == MRS else NOP


def name(word):
    op1, crn, crm, op2 = word >> 16 & 7, word >> 12 & 0xF, word >> 8 & 0xF, word >> 5 & 7
    return f"{'mrs' if word & CLASS == MRS else 'msr'} S3_{op1}_C{crn}_C{crm}_{op2}"


def rewrite(image, start, end):
    """Patch the instructions of image[start:end] in place, `end` an offset
    and not a length; the (offset, name) of each."""
    if not 0 <= start < end <= len(image) or start % 4:
        raise PatchError(f"{start:#x}..{end:#x} is no range of an image of {len(image):#x} bytes")
    done = []
    for at in range(start, end - 3, 4):
        word = struct.unpack_from("<I", image, at)[0]
        new = replacement(word)
        if new is not None:
            struct.pack_into("<I", image, at, new)
            done.append((at, name(word)))
    return done


def patch(image, ranges):
    """`rewrite` over every (start, end) of `ranges`; what was patched."""
    done = [hit for start, end in ranges for hit in rewrite(image, start, end)]
    if not done:
        raise PatchError("no Apple system register access in the image")
    return done
