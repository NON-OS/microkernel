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
"""Embedded Swift for NONOS (userland/nonos_swift): the choice of the
executable tests of test/embedded of the pinned Swift source that
swift-embedded-test carries (select.py, from the REQUIRES lines of
requires.py, the RUN lines of runs.py and the CHECK lines of checks.py),
and the table and compile list of its build (gen.py). The compiler, its
embedded standard library and the source are the swiftPackages of the
nixpkgs of flake.lock, never a download of this package."""
