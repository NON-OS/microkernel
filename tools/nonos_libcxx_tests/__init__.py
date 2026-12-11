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
"""libc++'s own tests (libcxx/test/std, LLVM 21.1.8) chosen for one runner
program, as libc-test are (O-R3): each *.pass.cpp whose lit directives
admit it under one fixed feature set, the same for NONOS and for the Linux
baseline, so both run the same list; every test left out is listed with
why. userland/nonos_libcxx/test/build-libcxx-test.sh compiles the list."""
