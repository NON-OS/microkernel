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
"""nonos_rust_sysroot OUT [--rt OBJ]: the x86_64-nonos-user sysroot in
OUT/lib/rustlib/x86_64-nonos-user, OUT being the toolchain tree
tools/nonos_rust_musl made (or any directory). OBJ is the std startup
object, target/nonos_rt.o by default. Run from the root of the tree, with the
pinned nightly whose rust-src carries the std layer of this tree."""

import argparse
import sys
from pathlib import Path

from . import sysroot

ROOT = Path(__file__).resolve().parent.parent.parent


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_rust_sysroot", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--rt", default=str(ROOT / "target" / sysroot.RT))
    a = ap.parse_args(argv)
    names = sysroot.build(a.out, a.rt, ROOT)
    print(f"nonos_rust_sysroot: {a.out}/lib/rustlib/{sysroot.TARGET}, {len(names)} crates and {sysroot.RT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
