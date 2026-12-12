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
"""The Kotlin compiler NONOS builds Kotlin programs with
(userland/nonos_kotlin): the release zip pinned by sha256 (pins.py),
unpacked into a directory of its own (tree.py). The compiler runs on the
boot JDK that tools/nonos_java pins, on the build machine; the classes it
makes run on the Java runtime of userland/nonos_java."""
