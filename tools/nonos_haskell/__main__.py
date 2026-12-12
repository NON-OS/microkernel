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
"""Print the path of the pinned GHC tree with its testsuite, its tarballs
fetched into the cache (NONOS_SRC_CACHE, default target/src-cache) and
unpacked under OUT (default target/haskell); with --archive KIND, the
cached file of that archive of pins.py instead (src, testsuite, boot, hadrian)."""

import argparse
import os
import sys

from . import pins, source


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_haskell", description=__doc__.split("\n\n")[0])
    ap.add_argument("out", nargs="?", default="target/haskell")
    ap.add_argument("--cache", default=os.environ.get("NONOS_SRC_CACHE", "target/src-cache"))
    ap.add_argument("--archive", choices=sorted(pins.ARCHIVES))
    a = ap.parse_args(argv)
    if a.archive:
        print(os.path.abspath(source.tarball(a.archive, a.cache)))
    else:
        print(os.path.abspath(source.source(a.out, a.cache)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
