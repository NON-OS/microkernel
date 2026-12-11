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
"""The pinned Lua release for NONOS (userland/nonos_lua): the source
tarball and the official test suite of the same version, each held to the
sha256 www.lua.org publishes beside it (pins.py) and unpacked into a
directory of its own. userland/nonos_lua/build.sh compiles the interpreter
from there, and embed.py turns the suite into the C table the lua-test
runner carries."""
