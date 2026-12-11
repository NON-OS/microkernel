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
"""Print the path of the pinned zig, or with --source the library of the
source release, fetched into DIR (NONOS_SRC_CACHE,
default target/src-cache) and unpacked under OUT (default target/zig)."""

import argparse
import os
import sys

from . import toolchain


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_zig", description=__doc__.split("\n\n")[0])
    ap.add_argument("out", nargs="?", default="target/zig")
    ap.add_argument("--cache", default=os.environ.get("NONOS_SRC_CACHE", "target/src-cache"))
    ap.add_argument("--source", action="store_true", help="print the library of the source release instead")
    a = ap.parse_args(argv)
    get = toolchain.source if a.source else toolchain.toolchain
    print(os.path.abspath(get(a.out, a.cache)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
