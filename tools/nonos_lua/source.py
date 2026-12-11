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
"""Fetch the pinned Lua tarballs into a cache, each refused unless its
sha256 is the pinned one, and unpack them under OUT, once."""

import os

from nonos_rust_musl.tree import fetch
from nonos_zig.toolchain import unpack

from . import pins


def source(out, cache):
    """The src directory of the pinned Lua release, fetched and unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    tarball = fetch(cache, pins.TARBALL, pins.URL, pins.SHA256)
    return os.path.dirname(unpack(tarball, out, pins.NAME, "src/lua.h"))


def tests(out, cache):
    """The directory of the pinned test suite, the one that holds all.lua."""
    os.makedirs(cache, exist_ok=True)
    tarball = fetch(cache, pins.TESTS_TARBALL, pins.TESTS_URL, pins.TESTS_SHA256)
    return os.path.dirname(unpack(tarball, out, pins.TESTS_NAME, "all.lua"))
