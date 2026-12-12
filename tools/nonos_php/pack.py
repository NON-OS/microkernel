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
"""The files php-test carries, as one pack the runner writes out under its
work directory (the format and reader of ruby-test: nonos_ruby.pack and
userland/nonos_ruby/suite/unpack.h), or laid out in a directory for a run
on the build machine; with --cases, the case list of the tree instead.

    python3 -m nonos_php.pack OUT --tree TREE --suite SUITE [--lay | --cases]"""

import argparse
import os
import struct
import sys

from nonos_ruby.pack import LIMIT, MAGIC, safe

from . import phpt
from .carry import Refused, carried, written


def pack(files):
    """The pack of (name, bytes) pairs."""
    out = [MAGIC]
    for name, data in files:
        if not safe(name):
            raise Refused(f"not a name the runner writes: {name}")
        if len(data) > LIMIT:
            raise Refused(f"{name} is too large for the pack")
        raw = name.encode("utf-8")
        out += [struct.pack("<I", len(raw)), raw, struct.pack("<I", len(data)), data]
    out.append(struct.pack("<I", 0))
    return b"".join(out)


def lay(files, out):
    for name, data in files:
        dest = os.path.join(out, name)
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        with open(dest, "wb") as f:
            f.write(data)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_php.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--tree", required=True, help="the PHP source tree of the pinned release")
    ap.add_argument("--suite", required=True, help="userland/nonos_php/suite")
    how = ap.add_mutually_exclusive_group()
    how.add_argument("--lay", action="store_true", help="lay the files out in OUT, no pack")
    how.add_argument("--cases", action="store_true", help="write the case list of the tree to OUT")
    a = ap.parse_args(argv)
    try:
        if a.cases:
            with open(a.out, "w", encoding="utf-8") as f:
                f.write(written(a.tree))
            print(f"nonos_php.pack: case list to {a.out}")
            return 0
        files = carried(a.tree, a.suite)
        if a.lay:
            lay(files, a.out)
        else:
            with open(a.out, "wb") as f:
                f.write(pack(files))
    except (Refused, phpt.Malformed, OSError) as e:
        print(f"nonos_php.pack: {e}", file=sys.stderr)
        return 1
    print(f"nonos_php.pack: {len(files)} files to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
