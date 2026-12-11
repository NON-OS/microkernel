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
"""libc-test on NONOS against the same suite on Linux (O-R2): two runner
logs (userland/nonos_musl/test/runner.c), the host baseline run-host.sh
writes against stock musl and the serial log of the booted run, read test by
test. The counts are the row pass counts against Linux; the tests that
pass on Linux and not on NONOS are the C library to fix, by name."""
