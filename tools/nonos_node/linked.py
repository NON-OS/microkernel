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
"""What node links, read from the makefiles configure writes, before any
compiling: every object of node.target.mk and of each static library of
the target it links. build-node.sh refuses the tree when node would link
an object of Turbofan (pipeline, turbofan-enabled), Sparkplug, Maglev,
WebAssembly or the trap handler of V8, or lacks turbofan-disabled.

    python3 -m nonos_node.linked OUT

OUT is the out directory of the configured tree. Prints the count of
archives and objects, or the refused objects and exits 1."""

import argparse
import os
import re
import sys

V8 = "deps/v8/src/"
REFUSED = tuple(V8 + p for p in (
    "compiler/pipeline.o", "compiler/turbofan-enabled.o", "baseline/baseline-compiler.o",
    "maglev/", "wasm/", "trap-handler/"))
NEEDED = V8 + "compiler/turbofan-disabled.o"
ARCHIVE = re.compile(r"\$\(obj\)\.target/((?:[^ /]+/)*)lib([^ /]+)\.a")
OBJECT = re.compile(r"\$\(obj\)\.target/\$\(TARGET\)/(\S+\.o)")


def objects(path):
    """The objects the makefile at PATH compiles."""
    with open(path) as f:
        return OBJECT.findall(f.read())


def archives(out):
    """The makefile of each static library of the target node.target.mk
    links, in OUT. A library with no makefile is refused."""
    with open(os.path.join(out, "node.target.mk")) as f:
        text = f.read()
    found = []
    for path, name in sorted(set(ARCHIVE.findall(text))):
        mk = os.path.join(out, path, name + ".target.mk")
        if not os.path.isfile(mk):
            raise FileNotFoundError(f"lib{name}.a has no makefile {mk}")
        found.append(mk)
    return found


def check(out):
    """The archive makefiles and objects node links, and the refusals:
    objects of a compiler, and NEEDED when it is missing."""
    mks = archives(out)
    linked = set(objects(os.path.join(out, "node.target.mk")))
    for mk in mks:
        linked.update(objects(mk))
    refused = sorted(o for o in linked if o.startswith(REFUSED))
    if NEEDED not in linked:
        refused.append(f"{NEEDED} missing")
    return mks, linked, refused


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_node.linked", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    a = ap.parse_args(argv)
    try:
        mks, linked, refused = check(a.out)
    except OSError as e:
        print(f"nonos_node.linked: {e}", file=sys.stderr)
        return 1
    if refused:
        print("nonos_node.linked: node would link " + ", ".join(refused), file=sys.stderr)
        return 1
    print(f"nonos_node.linked: {len(mks)} archives, {len(linked)} objects, no compiler")
    return 0


if __name__ == "__main__":
    sys.exit(main())
