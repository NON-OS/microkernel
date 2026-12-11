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
"""The sources the Node.js port is built from. NODE is the LTS source
tarball and the sha256 nodejs.org/dist/vVERSION/SHASUMS256.txt gives for it.
LIBUV is the libuv release deps/uv in that tarball is taken from, as
dist.libuv.org serves it: Node.js ships libuv without its tests, so the
upstream test runner comes from here. dist.libuv.org publishes a signature
and no checksum, so its sha256 is the one of the file as fetched when the
pin was written; its include directory is byte for byte the one in NODE."""

import collections

Source = collections.namedtuple("Source", "name tarball url sha256")

VERSION = "26.15.0"
NODE = Source(
    f"node-v{VERSION}",
    f"node-v{VERSION}.tar.xz",
    f"https://nodejs.org/dist/v{VERSION}/node-v{VERSION}.tar.xz",
    "b41e7fba2d7ecb25d3a6155bb6a4308023ac1df783e05ae078d3e24340235f4b",
)

UV_VERSION = "1.52.1"
LIBUV = Source(
    f"libuv-v{UV_VERSION}",
    f"libuv-v{UV_VERSION}.tar.gz",
    f"https://dist.libuv.org/dist/v{UV_VERSION}/libuv-v{UV_VERSION}.tar.gz",
    "66d511b9e6e334c0e62279eb234fbfb2b3110b1479c09b95b44c7afca8cff9e7",
)

SOURCES = {"node": NODE, "libuv": LIBUV}
