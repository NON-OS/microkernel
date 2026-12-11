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
"""test262 on NONOS against the same runner on Linux (O-R6): QuickJS-ng
run-test262, the release `js` is built from, over the test262 commit that
release pins, its tree carried on a packages drive. tree.py pins that tree
by one digest; parse.py and compare.py read two runs' logs and hold NONOS
failures against Linux by name. userland/nonos_js/test262/build.sh
builds the runner and lays out the tree of the drive."""
