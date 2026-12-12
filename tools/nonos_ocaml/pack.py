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
"""The files ocaml-test carries, as one pack the runner writes out under
its work directory (the format and reader of ruby-test: nonos_ruby.pack
and userland/nonos_ruby/suite/unpack.h): cases.txt, which must be the
list select.py makes of the pinned tree, and for each of its run lines
DIR/X.ml the reference DIR/X.reference of testsuite/tests, or an empty
file where the test has none (ocamltest then wants no output). With
--cases, the case list of the tree instead.

    python3 -m nonos_ocaml.pack OUT --tree TREE --suite SUITE [--cases]"""

import argparse
import os
import struct
import sys

from nonos_ruby.pack import LIMIT, MAGIC, safe

from . import select
from .wrap import runs


class Refused(Exception):
    pass


def carried(tree, suite):
    """(name, bytes) of every file the pack holds."""
    with open(os.path.join(suite, "cases.txt"), "rb") as f:
        listed = f.read()
    if listed.decode("utf-8") != select.written(tree):
        raise Refused("cases.txt is not the list select.py makes of the tree: run it again")
    files = [("cases.txt", listed)]
    for name in runs(listed.decode("utf-8")):
        ref = name[:-3] + ".reference"
        path = os.path.join(tree, "testsuite", "tests", ref)
        data = b""
        if os.path.exists(path):
            with open(path, "rb") as f:
                data = f.read()
        files.append((ref, data))
    return files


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


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_ocaml.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--tree", required=True, help="the OCaml source tree of the pinned release")
    ap.add_argument("--suite", required=True, help="userland/nonos_ocaml/suite")
    ap.add_argument("--cases", action="store_true", help="write the case list of the tree to OUT")
    a = ap.parse_args(argv)
    try:
        if a.cases:
            with open(a.out, "w", encoding="utf-8") as f:
                f.write(select.written(a.tree))
            print(f"nonos_ocaml.pack: case list to {a.out}")
            return 0
        files = carried(a.tree, a.suite)
        with open(a.out, "wb") as f:
            f.write(pack(files))
    except (Refused, OSError) as e:
        print(f"nonos_ocaml.pack: {e}", file=sys.stderr)
        return 1
    print(f"nonos_ocaml.pack: {len(files)} files to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
