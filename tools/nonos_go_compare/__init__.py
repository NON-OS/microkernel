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
"""go test std on NONOS against the same Go on Linux (O-R4): the report
userland/nonos_go/gotests.py writes over the booted runs (report --json)
and `go test -json std` from the same toolchain on Linux, held package by
package and test by test. The first line is the count of the row; the packages
ok on Linux and not on NONOS, and the tests that pass on Linux and fail on
NONOS, follow by name."""
