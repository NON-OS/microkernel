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
"""No tracked Cargo.lock pins a crate below the version its advisory fixed,
or a crate deny.toml bans.

The supply-chain job scans the locks the flake bill of materials lists.
A lock it does not list, such as those of a test harness, went unscanned and kept
ctutils 0.4.2 after RUSTSEC-2026-0385 (NKA-2026-136). This reads every
Cargo.lock git tracks, so a floor here holds in all of them. cargo deny reads
the root lock alone, so the bans of deny.toml are held over the rest here too
(NKA-2026-145).
"""
import subprocess
import sys

# crate: (lowest version without the advisory, the advisory)
FLOORS = {
    "ctutils": ((0, 4, 4), "RUSTSEC-2026-0385"),
}

# deny.toml [bans] deny, by name: crates no lock may carry.
BANNED = {"openssl", "openssl-sys"}


def version(text):
    """(major, minor, patch) of a lock version string, or None."""
    core = text.split("-", 1)[0].split("+", 1)[0]
    parts = core.split(".")
    if len(parts) != 3 or not all(p.isdigit() for p in parts):
        return None
    return tuple(int(p) for p in parts)


def packages(lock_text):
    """Each (name, version) a lock pins, read from its [[package]] tables."""
    name = None
    for line in lock_text.splitlines():
        line = line.strip()
        if line == "[[package]]":
            name = None
        elif line.startswith("name = "):
            name = line[len("name = "):].strip('"')
        elif line.startswith("version = ") and name is not None:
            yield name, line[len("version = "):].strip('"')
            name = None


def below(lock_text):
    """Each pin in one lock that sits under its floor, as a message."""
    out = []
    for name, ver in packages(lock_text):
        if name in BANNED:
            out.append("%s %s is banned by deny.toml" % (name, ver))
            continue
        if name not in FLOORS:
            continue
        floor, advisory = FLOORS[name]
        got = version(ver)
        if got is None or got < floor:
            want = ".".join(str(x) for x in floor)
            out.append("%s %s is below %s (%s)" % (name, ver, want, advisory))
    return out


def main():
    files = subprocess.run(
        ["git", "ls-files", "*Cargo.lock"],
        check=True, capture_output=True, text=True,
    ).stdout.split()
    bad = []
    for path in files:
        with open(path, encoding="utf-8") as f:
            bad += ["%s: %s" % (path, m) for m in below(f.read())]
    if bad:
        print("\n".join(bad), file=sys.stderr)
        return 1
    print("ok %d lock files above every advisory floor, none with a banned crate" % len(files))
    return 0


if __name__ == "__main__":
    sys.exit(main())
