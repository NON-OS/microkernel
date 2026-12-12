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
"""The pinned GHC release for NONOS (userland/nonos_haskell): the archives
of pins.py, each held to its sha256, and the source tree with its testsuite
unpacked into a directory of its own (source.py); the choice of the
testsuite tests haskell-test carries (select.py, setup.py, text.py), their
modules (wrap.py) and the pack of their expected outputs (pack.py).
userland/nonos_haskell/build.sh builds the cross compiler from there."""
