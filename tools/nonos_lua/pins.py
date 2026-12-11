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
"""The Lua release NONOS builds: the source tarball of www.lua.org/ftp and
the test suite of www.lua.org/tests for the same version, with the sha256
each page gives."""

VERSION = "5.5.1"
NAME = f"lua-{VERSION}"
TARBALL = f"{NAME}.tar.gz"
URL = f"https://www.lua.org/ftp/{TARBALL}"
SHA256 = "1c4b4068d67061f2a2231ad2b5422e77acea1487ea9890f6320af614f4373dce"

# The official test suite of the same version: all.lua and the files it runs.
TESTS_NAME = f"{NAME}-tests"
TESTS_TARBALL = f"{TESTS_NAME}.tar.gz"
TESTS_URL = f"https://www.lua.org/tests/{TESTS_TARBALL}"
TESTS_SHA256 = "da07b543872dc0bb2ff12aabd0c248578d78df3eb6b67efdc537a46d455c7f31"
