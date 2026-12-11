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
"""The files ruby-test carries, as one pack the runner (suite/unpack.h)
writes out under its work directory, or laid out in a directory for the
Linux reference run (suite/host.sh).

    python3 -m nonos_ruby.pack OUT --src TREE --suite SUITE [--lib LIB] [--lay]

The pack: MAGIC, then for each file a 4-byte little-endian name length, the
name, a 4-byte little-endian size and the bytes, and a name length of 0 at
the end. A name is relative, its parts neither empty, "." nor "..", and the
runner refuses any other."""

import argparse
import os
import shutil
import struct
import sys

from .carry import Refused, carried

MAGIC = b"NRTPACK1"
LIMIT = 0xFFFFFFFF


def safe(name):
    """A name the runner writes: relative, no empty, "." or ".." part, and
    shorter than the 256 bytes unpack.h holds a name in."""
    parts = name.split("/")
    return (0 < len(name.encode("utf-8")) < 256 and not name.startswith("/")
            and all(p not in ("", ".", "..") for p in parts))


def pack(files):
    """The pack of (name, path) pairs."""
    out = [MAGIC]
    for name, path in files:
        raw = name.encode("utf-8")
        if not safe(name):
            raise Refused(f"not a name the runner writes: {name}")
        with open(path, "rb") as f:
            data = f.read()
        if len(data) > LIMIT:
            raise Refused(f"{path} is too large for the pack")
        out += [struct.pack("<I", len(raw)), raw, struct.pack("<I", len(data)), data]
    out.append(struct.pack("<I", 0))
    return b"".join(out)


def lay(files, out):
    """Copy each file to OUT/NAME."""
    for name, path in files:
        dest = os.path.join(out, name)
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        shutil.copyfile(path, dest)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_ruby.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--src", required=True, help="the unpacked CRuby tree")
    ap.add_argument("--suite", required=True, help="userland/nonos_ruby/suite")
    ap.add_argument("--lib", help="the installed library, usr/lib/ruby/4.0.0")
    ap.add_argument("--lay", action="store_true", help="lay the files out in OUT, no pack")
    a = ap.parse_args(argv)
    try:
        files = carried(a.src, a.suite, a.lib)
        if a.lay:
            lay(files, a.out)
        else:
            with open(a.out, "wb") as f:
                f.write(pack(files))
    except (Refused, OSError) as e:
        print(f"nonos_ruby.pack: {e}", file=sys.stderr)
        return 1
    print(f"nonos_ruby.pack: {len(files)} files to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
