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
"""The pinned Zig toolchain for NONOS programs (userland/nonos_zig): one
release, the x86_64-linux host build, held to the sha256 ziglang.org
publishes in its download index (pins.py), unpacked into a directory of its
own. userland/nonos_zig/build.sh takes the compiler and its library from
there and patches a copy of the library for NONOS."""
