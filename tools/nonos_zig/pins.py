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
"""The Zig release NONOS programs are built with: the x86_64-linux tarball
and the sha256 ziglang.org/download/index.json gives for it."""

VERSION = "0.17.1"
NAME = f"zig-x86_64-linux-{VERSION}"
TARBALL = f"{NAME}.tar.xz"
URL = f"https://ziglang.org/download/{VERSION}/{TARBALL}"
SHA256 = "3581863e3cbcfd0fce0efc682ce7e9e93da96668a977791d356a26d2a7e9b17a"

# The source release of the same version: the library with the tests and
# the test data the std suite reads, which the binary release leaves out.
SRC_NAME = f"zig-{VERSION}"
SRC_TARBALL = f"{SRC_NAME}.tar.xz"
SRC_URL = f"https://ziglang.org/download/{VERSION}/{SRC_TARBALL}"
SRC_SHA256 = "1e89bf06610b769a8c77676c6c8d54b093a0db60f4891f2f91014829012f0e24"
