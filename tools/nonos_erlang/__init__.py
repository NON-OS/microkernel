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
"""The pinned Erlang/OTP release for NONOS (userland/nonos_erlang): the
source tarball of the release page of erlang/otp, held to the sha256 of the
SHA256.txt published with it and unpacked into a directory of its own
(source.py); the choice of the test cases erlang-test runs (select.py) and
the pack it carries (pack.py). userland/nonos_erlang/build.sh configures
and compiles the emulator from there."""
