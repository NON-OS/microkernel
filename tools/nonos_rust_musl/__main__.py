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
"""nonos_rust_musl OUT [--cache DIR]: the toolchain tree for the packages
drive, in OUT, from downloads kept in DIR (NONOS_SRC_CACHE, default
target/src-cache)."""

import argparse
import os
import sys

from . import pins, tree


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_rust_musl", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--cache", default=os.environ.get("NONOS_SRC_CACHE", "target/src-cache"))
    a = ap.parse_args(argv)
    done = tree.build(a.out, a.cache, pins.PINS)
    print(f"nonos_rust_musl: {a.out}, nightly {pins.NIGHTLY}; {len(done)} programs use "
          f"{tree.NEW_LOADER.decode()}: {', '.join(done)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
