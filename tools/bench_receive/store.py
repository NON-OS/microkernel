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
"""Where a pushed file may go, decided before a byte is written."""

import re
from pathlib import Path

# 64 MiB: a whole boot log is 128 KiB, a screenshot a few MiB.
MAX_BYTES = 64 << 20

_NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,127}")


def target(root, request_path):
    """The file a PUT to `request_path` writes in `root`, or None. Only the
    last path segment names it, and only letters, digits, dot, dash and
    underscore, not starting with a dot, so no path can leave `root`."""
    name = request_path.split("?", 1)[0].rstrip("/").rsplit("/", 1)[-1]
    if not _NAME.fullmatch(name):
        return None
    return Path(root) / name


def size_ok(length_header):
    """True for a Content-Length this accepts: a plain number up to MAX_BYTES."""
    if length_header is None or not length_header.isdigit():
        return False
    return int(length_header) <= MAX_BYTES
