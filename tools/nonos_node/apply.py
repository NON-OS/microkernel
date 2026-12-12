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
"""The patch series of userland/nonos_node/patches applied to the pinned
Node.js source with no fuzz, as build-node.sh applies it, onto only the
files the series changes, taken from the tarball once its sha256 is the
pinned one. The taking and applying are those of the Java port
(nonos_java.apply), which holds their tests.

    python3 -m nonos_node.apply [--cache DIR]

Prints the count of patches and files applied."""

import argparse
import os
import sys

from nonos_java import apply
from nonos_rust_musl.tree import fetch

from . import pins

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PATCHES = os.path.join(ROOT, "userland", "nonos_node", "patches")


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_node.apply", description=__doc__.split("\n\n")[0])
    ap.add_argument("--cache", default=os.environ.get("NONOS_SRC_CACHE", "target/src-cache"))
    a = ap.parse_args(argv)
    os.makedirs(a.cache, exist_ok=True)
    src = pins.NODE
    tarball = fetch(a.cache, src.tarball, src.url, src.sha256)
    patches, files = apply.check(tarball, src.name, PATCHES)
    print(f"nonos_node: {patches} patches apply with no fuzz to {files} files of {src.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
