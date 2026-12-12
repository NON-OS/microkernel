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
"""Print the path of the pinned OpenJDK source (`source`), of the boot JDK
(`bootjdk`), of zlib (`zlib`) or of libffi (`libffi`), fetched into DIR (NONOS_SRC_CACHE, default
target/src-cache) and unpacked under OUT (default target/openjdk). With
`zlib --into TREE` the library is also put into that OpenJDK source tree,
and the directory it is in there is printed."""

import argparse
import os
import sys

from . import bundled_zlib, tree


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_java", description=__doc__.split("\n\n")[0])
    ap.add_argument("what", choices=("source", "bootjdk", "zlib", "libffi"))
    ap.add_argument("out", nargs="?", default="target/openjdk")
    ap.add_argument("--cache", default=os.environ.get("NONOS_SRC_CACHE", "target/src-cache"))
    ap.add_argument("--into", help="with zlib: the OpenJDK source tree to put the library in")
    a = ap.parse_args(argv)
    get = {"source": tree.source, "bootjdk": tree.boot_jdk, "zlib": bundled_zlib.release,
           "libffi": tree.libffi}[a.what]
    got = get(a.out, a.cache)
    if a.what == "zlib" and a.into:
        got = bundled_zlib.bundle(got, a.into)
    print(os.path.abspath(got))
    return 0


if __name__ == "__main__":
    sys.exit(main())
