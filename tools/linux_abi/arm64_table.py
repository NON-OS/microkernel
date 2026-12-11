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
OUT = Path("userland/capsule_linux/src/linux/abi/arm64")
# The table is written in parts of at most this many calls, so no file of
# it runs past the tree 125-line limit.
PART = 90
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


LICENSE = """// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
// Written by tools/linux_abi/arm64_table.py from Linux v6.12's
// scripts/syscall.tbl (arm64's 64-bit ABIs) and arch/x86/entry/syscalls/syscall_64.tbl.
// Do not edit; run the tool.
"""


def render(pairs, unmatched):
    """The table as files under OUT: mod.rs; lookup.rs, which sends each
    number to the part that holds its range; and the parts, each a run of
    PART calls named for its first number."""
    parts = [pairs[i : i + PART] for i in range(0, len(pairs), PART)]
    firsts = [p[0][0] for p in parts]
    names = [f"from_{f}" for f in firsts]
    gone = ", ".join(str(n) for n in unmatched) or "none"
    mods = "\n".join(f"mod {n};" for n in sorted(names + ["lookup"]))
    out = {
        OUT / "mod.rs": f"""{LICENSE}
//! An arm64 program's system-call numbers, as the x86_64 numbers of the same
//! kernel entry points, which are the numbers the personality serves. An
//! arm64 number with no x86_64 entry ({gone}) has none here.

{mods}

pub use lookup::to_x86_64;
"""
    }
    arms = []
    for i, (first, name) in enumerate(zip(firsts, names)):
        span = f"{first}..={firsts[i + 1] - 1}" if i + 1 < len(firsts) else f"{first}.."
        arms.append(f"        {span} => super::{name}::to_x86_64(nr),")
    arms = "\n".join(arms)
    out[OUT / "lookup.rs"] = f"""{LICENSE}
//! An arm64 call number sent to the part of the table that holds its range.

/// The x86_64 number of arm64 call `nr`, or None.
pub fn to_x86_64(nr: u64) -> Option<u64> {{
    match nr {{
{arms}
    }}
}}
"""
    for i, (part, name) in enumerate(zip(parts, names)):
        last = f"to {firsts[i + 1] - 1}" if i + 1 < len(firsts) else "and up"
        # The comments in one column, as rustfmt lines them up.
        width = max(len(f"{a} => {x},") for a, x, _ in part)
        rows = "\n".join(f"        {f'{a} => {x},':<{width}} // {s}" for a, x, s in part)
        out[OUT / f"{name}.rs"] = f"""{LICENSE}
//! The arm64 calls numbered {firsts[i]} {last}, as their x86_64 numbers.

/// The x86_64 number of arm64 call `nr`, {firsts[i]} {last}, or None.
pub(super) fn to_x86_64(nr: u64) -> Option<u64> {{
    Some(match nr {{
{rows}
        _ => return None,
    }})
}}
"""
    return out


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
    outs = {**render(pairs, unmatched), GUEST_OUT: render_guest(pairs)}
    # A part left from a table of another length is stale too.
    extra = sorted(set(OUT.glob("*.rs")) - set(outs))
    if "--check" in sys.argv:
        for path, text in outs.items():
            if not path.exists() or path.read_text() != text:
                sys.exit(f"{path} is stale; run tools/linux_abi/arm64_table.py")
        if extra:
            sys.exit(f"{extra[0]} is stale; run tools/linux_abi/arm64_table.py")
        return
    OUT.mkdir(exist_ok=True)
    for path in extra:
        path.unlink()
    for path, text in outs.items():
        path.write_text(text)
    print(f"{OUT}: {len(pairs)} calls; {len(unmatched)} arm64 calls with no x86_64 entry")


if __name__ == "__main__":
    main()
