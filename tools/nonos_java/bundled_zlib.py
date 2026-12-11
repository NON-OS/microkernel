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
"""zlib for the OpenJDK build. Upstream OpenJDK carries the zlib sources in
src/java.base/share/native/libzip/zlib and compiles them into libzip and
the launcher; the Debian tarball (pins.py) leaves that directory out. The
pinned zlib release is fetched, held to its sha256 and unpacked, and
`bundle` puts its C sources and headers where the build looks for them,
under the two names OpenJDK gives them."""

import os
import shutil

from nonos_rust_musl.tree import fetch

from . import pins, tree

PLACE = "src/java.base/share/native/libzip/zlib"
# The names OpenJDK gives them: libzip has an Adler32.c and a CRC32.c of its own.
RENAMED = {"adler32.c": "zadler32.c", "crc32.c": "zcrc32.c"}


def release(out, cache):
    """The pinned zlib source tree, fetched and unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    tarball = fetch(cache, pins.ZLIB_TARBALL, pins.ZLIB_URL, pins.ZLIB_SHA256)
    return tree.unpack(tarball, out, pins.ZLIB_NAME)


def bundle(zlib_root, jdk_src):
    """Copy the library (the .c and .h files at the top of `zlib_root`, no
    example, test or contrib file) into `jdk_src`. Returns the directory.
    A tree that has one already is left alone: that is the copy upstream carries."""
    dest = os.path.join(jdk_src, PLACE)
    if not os.path.isdir(os.path.dirname(dest)):
        raise SystemExit(f"{jdk_src}: not an OpenJDK source tree (no {os.path.dirname(PLACE)})")
    if os.path.isdir(dest):
        return dest
    names = sorted(n for n in os.listdir(zlib_root)
                   if n.endswith((".c", ".h")) and os.path.isfile(os.path.join(zlib_root, n)))
    if "inflate.c" not in names or "zlib.h" not in names:
        raise SystemExit(f"{zlib_root}: not a zlib source tree")
    part = dest + ".part"
    shutil.rmtree(part, ignore_errors=True)
    os.makedirs(part)
    for n in names:
        shutil.copyfile(os.path.join(zlib_root, n), os.path.join(part, RENAMED.get(n, n)))
    os.rename(part, dest)
    return dest
