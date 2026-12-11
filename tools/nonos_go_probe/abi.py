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
"""The call table of the kernel as abi/syscalls.toml publishes it: for each
call its number, its four-letter tag and the capabilities its gate asks for, and the
capability bits of abi/caps.toml. The probe answers no call the table does
not hold, and ends a program that makes one its capabilities do not cover,
as the kernel ends a capsule that calls outside its manifest."""

import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def tag(nr):
    """The four ASCII bytes a call number is, or its hex when it is not."""
    raw = (nr & 0xFFFFFFFF).to_bytes(4, "little")
    if nr >> 32 == 0 and all(0x30 <= b <= 0x5A for b in raw):
        return raw.decode()
    return f"{nr:#x}"


def number(name):
    return int.from_bytes(name.encode(), "little")


def _upper(cap):
    """FileSystem as abi/caps.toml spells it: FILE_SYSTEM."""
    out = []
    for i, c in enumerate(cap):
        if c.isupper() and i and (cap[i - 1].islower() or cap[i + 1:i + 2].islower()):
            out.append("_")
        out.append(c.upper())
    return "".join(out)


class Table:
    def __init__(self, root=ROOT):
        with open(root / "abi/syscalls.toml", "rb") as f:
            self.calls = {d["nr"]: d for d in tomllib.load(f)["desc"].values() if "nr" in d}
        with open(root / "abi/caps.toml", "rb") as f:
            self.bits = tomllib.load(f)["bits"]

    def known(self, nr):
        return nr in self.calls

    def mask(self, names):
        """The bits of the named capabilities; "valid_token" is none."""
        return sum(self.bits[_upper(n)] for n in names if n != "valid_token")

    def missing(self, nr, held):
        """The capabilities the gate of call nr asks for that held lacks,
        by name; empty when the call passes."""
        d = self.calls[nr]
        if "caps_any" in d:
            ok = any(held & self.mask([n]) for n in d["caps_any"])
            return [] if ok else list(d["caps_any"])
        return [n for n in d.get("caps", []) if n != "valid_token" and not held & self.mask([n])]
