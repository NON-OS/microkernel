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
"""Receive the files a machine under test sends with the Terminal `push`.

A bare-metal machine with no serial port gets its logs off by `push <file>
<host>:<port>/<name>`, an HTTP PUT. This is the other end, run on the
machine beside it: each PUT is written to one directory under the last
segment of its path, and nothing else is accepted. __main__.py runs it.
"""
