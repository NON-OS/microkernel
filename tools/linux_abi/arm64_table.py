#!/usr/bin/env python3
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
"""Write the Linux personality arm64 system-call table.

The personality serves calls by their x86_64 numbers. An arm64 program uses
the generic table instead, so this maps each arm64 number to the x86_64
number of the same kernel entry point, by the symbol of the entry: sys_openat is
56 on arm64 and 257 on x86_64. the table of arm64 is scripts/syscall.tbl
(arch/arm64/tools/syscall_64.tbl links to it), read for the ABIs
arch/arm64/kernel/Makefile.syscalls names for 64-bit: common, 64, renameat,
rlimit and memfd_secret. Both tables are pinned to Linux v6.12 by sha256.

    tools/linux_abi/arm64_table.py <scripts/syscall.tbl> <syscall_64.tbl> [--check]
"""
import hashlib
import sys
from pathlib import Path

PINS = {
    "syscall.tbl": "8872daa692005172eccfee147ee38591ce2c005103026ea33a049f044418d41d",
    "syscall_64.tbl": "980ce3115028c71c5618e7864d262017bde8103bcfe7b413147a14fd312c92ac",
}
OUT = Path("userland/capsule_linux/src/linux/abi/arm64.rs")
# The other direction, for the hostile guests, which name calls by x86_64
# number and run on either architecture.
GUEST_OUT = Path("userland/linux_guests/src/arm64_nr.rs")
# arch/arm64/kernel/Makefile.syscalls (v6.12): syscall_abis_64 += renameat
# rlimit memfd_secret, on top of the common and 64 every 64-bit ABI takes.
ARM64_ABIS = {"common", "64", "renameat", "rlimit", "memfd_secret"}
# Entries the two tables name differently for one call. On a 64-bit ABI
# fadvise64_64(fd, offset, len, advice) is the fadvise64 of x86_64 exactly.
ALIASES = {"sys_fadvise64_64": "sys_fadvise64"}


def pinned(path, name):
    data = Path(path).read_bytes()
    got = hashlib.sha256(data).hexdigest()
    if got != PINS[name]:
        sys.exit(f"{path}: sha256 {got}, want the v6.12 file {PINS[name]}")
    return data.decode()


def arm64(text):
    out = {}
    for line in text.splitlines():
        f = line.split()
        if len(f) >= 4 and f[0].isdigit() and f[1] in ARM64_ABIS:
            out[int(f[0])] = f[3]
    return out


def x86_64(text):
    out = {}
    for line in text.splitlines():
        f = line.split()
        # sys_ni_syscall is "not implemented", shared by every retired call:
        # never a match.
        if len(f) >= 4 and f[0].isdigit() and f[1] in ("common", "64") and f[3] != "sys_ni_syscall":
            out[f[3]] = int(f[0])
    return out


def render(pairs, unmatched):
    rows = "\n".join(f"        {a} => {x}, // {s}" for a, x, s in pairs)
    gone = ", ".join(str(n) for n in unmatched) or "none"
    return f"""// NONOS Operating System (AGPL-3.0-or-later)
// Written by tools/linux_abi/arm64_table.py from Linux v6.12's
// scripts/syscall.tbl (arm64's 64-bit ABIs) and arch/x86/entry/syscalls/syscall_64.tbl.
// Do not edit; run the tool.

//! An arm64 program's system-call numbers, as the x86_64 numbers of the same
//! kernel entry points, which are the numbers the personality serves. An
//! arm64 number with no x86_64 entry ({gone}) has none here.

/// The x86_64 number of arm64 call `nr`, or None.
pub fn to_x86_64(nr: u64) -> Option<u64> {{
    Some(match nr {{
{rows}
        _ => return None,
    }})
}}
"""


def render_guest(pairs):
    rows = "\n".join(f"        {x} => {a}, // {s}" for a, x, s in sorted(pairs, key=lambda p: p[1]))
    return f"""// NONOS Operating System (AGPL-3.0-or-later)
// Written by tools/linux_abi/arm64_table.py from Linux v6.12's
// scripts/syscall.tbl (arm64's 64-bit ABIs) and arch/x86/entry/syscalls/syscall_64.tbl.
// Do not edit; run the tool.

//! The arm64 number of the call x86_64 numbers `nr`: the same kernel entry
//! point. The calls arm64 does not have (open, fork, poll and the rest of
//! the legacy set) have none here; sys.rs makes them from their *at and
//! clone forms.

/// The arm64 number of x86_64 call `nr`, or None.
pub fn from_x86_64(nr: u64) -> Option<u64> {{
    Some(match nr {{
{rows}
        _ => return None,
    }})
}}
"""


def main():
    a = [x for x in sys.argv[1:] if not x.startswith("--")]
    generic = arm64(pinned(a[0], "syscall.tbl"))
    x86 = x86_64(pinned(a[1], "syscall_64.tbl"))
    pairs, unmatched = [], []
    for nr in sorted(generic):
        sym = ALIASES.get(generic[nr], generic[nr])
        if sym in x86:
            pairs.append((nr, x86[sym], sym))
        elif sym != "sys_ni_syscall":
            unmatched.append(nr)
    outs = {OUT: render(pairs, unmatched), GUEST_OUT: render_guest(pairs)}
    if "--check" in sys.argv:
        for path, text in outs.items():
            if path.read_text() != text:
                sys.exit(f"{path} is stale; run tools/linux_abi/arm64_table.py")
        return
    for path, text in outs.items():
        path.write_text(text)
    print(f"{OUT}: {len(pairs)} calls; {len(unmatched)} arm64 calls with no x86_64 entry")


if __name__ == "__main__":
    main()
